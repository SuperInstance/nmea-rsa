use nmea_rsa::{facts_as_lines, lift_log, lift_sentence, xor_checksum, Arg, Lifted, Reject};

fn sentence(payload: &str) -> String {
    format!("${payload}*{:02X}", xor_checksum(payload))
}

fn int_pred(facts: &[nmea_rsa::Fact], pred: &str) -> i64 {
    match facts.iter().find(|f| f.pred == pred).map(|f| &f.args[1]) {
        Some(Arg::Int(value)) => *value,
        other => panic!("{pred}: {other:?}"),
    }
}

fn atom_pred<'a>(facts: &'a [nmea_rsa::Fact], pred: &str) -> &'a str {
    match facts.iter().find(|f| f.pred == pred).map(|f| &f.args[1]) {
        Some(Arg::Atom(value)) => value,
        other => panic!("{pred}: {other:?}"),
    }
}

fn assert_source(facts: &[nmea_rsa::Fact], source_id: &str, line: &str) {
    assert!(facts
        .iter()
        .all(|f| f.source_id == source_id && f.sentence == line));
}

fn assert_no_pred(facts: &[nmea_rsa::Fact], pred: &str) {
    assert!(facts.iter().all(|f| f.pred != pred), "unexpected {pred}");
}

#[test]
fn starboard_and_port_store_integer_tenths() {
    let line = "$IIRSA,10.5,A,-2.3,A*58";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "rsa_starboard_e1deg"), 105);
            assert_eq!(int_pred(&facts, "rsa_port_e1deg"), -23);
            assert_eq!(atom_pred(&facts, "rsa_starboard_status"), "A");
            assert_eq!(atom_pred(&facts, "rsa_port_status"), "A");
            assert_source(&facts, "nmea1", line);
        }
        other => panic!("{other:?}"),
    }
}

/// First falsifier: missing angle is not zero. Both status letters stay.
#[test]
fn missing_angles_are_not_zero_and_status_letters_stay() {
    let line = "$IIRSA,,A,,A*40";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            assert_no_pred(&facts, "rsa_starboard_e1deg");
            assert_no_pred(&facts, "rsa_port_e1deg");
            assert_eq!(atom_pred(&facts, "rsa_starboard_status"), "A");
            assert_eq!(atom_pred(&facts, "rsa_port_status"), "A");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_port_angle_is_not_zero() {
    let line = "$IIRSA,10.5,A,,A*5A";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "rsa_starboard_e1deg"), 105);
            assert_no_pred(&facts, "rsa_port_e1deg");
            assert_eq!(atom_pred(&facts, "rsa_port_status"), "A");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn both_status_letters_are_kept_when_void() {
    match lift_sentence("nmea1", "$IIRSA,10.5,V,-2.3,V*58") {
        Lifted::Facts(facts) => {
            assert_eq!(atom_pred(&facts, "rsa_starboard_status"), "V");
            assert_eq!(atom_pred(&facts, "rsa_port_status"), "V");
            assert_eq!(int_pred(&facts, "rsa_starboard_e1deg"), 105);
            assert_eq!(int_pred(&facts, "rsa_port_e1deg"), -23);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn disagreeing_status_letters_stay_separate() {
    let line = sentence("IIRSA,10.5,A,-2.3,V");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(atom_pred(&facts, "rsa_starboard_status"), "A");
            assert_eq!(atom_pred(&facts, "rsa_port_status"), "V");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn zero_angle_stays_zero() {
    let line = sentence("IIRSA,0.0,A,0.0,A");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "rsa_starboard_e1deg"), 0);
            assert_eq!(int_pred(&facts, "rsa_port_e1deg"), 0);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_checksum_emits_no_facts() {
    match lift_sentence("nmea1", "$IIRSA,10.5,A,-2.3,A*00") {
        Lifted::Rejected(Reject::BadChecksum { expected, found }) => {
            assert_eq!(expected, 0x58);
            assert_eq!(found, 0x00);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_checksum_emits_no_facts() {
    match lift_sentence("nmea1", "$IIRSA,10.5,A,-2.3,A") {
        Lifted::Rejected(Reject::MissingChecksum) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn unknown_sentence_is_rejected() {
    match lift_sentence("nmea1", "$HEROT,-12.5,A*30") {
        Lifted::Rejected(Reject::UnknownSentence(id)) => assert_eq!(id, "ROT"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn extra_fractional_digit_is_malformed() {
    match lift_sentence("nmea1", &sentence("IIRSA,10.55,A,-2.3,A")) {
        Lifted::Rejected(Reject::Malformed(_)) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn facts_as_lines_quotes_atoms() {
    let line = "$IIRSA,10.5,A,-2.3,A*58";
    match lift_sentence("nmea1", line) {
        Lifted::Facts(facts) => {
            let text = facts_as_lines(&facts);
            assert!(text.contains("sentence('nmea1', 'rsa', 'II')."));
            assert!(text.contains("rsa_starboard_e1deg('nmea1', 105)."));
            assert!(text.contains("rsa_port_e1deg('nmea1', -23)."));
            assert!(text.contains("rsa_starboard_status('nmea1', 'A')."));
            assert!(text.contains("rsa_port_status('nmea1', 'A')."));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn rejected_lines_do_not_consume_ids() {
    let log = "$IIRSA,10.5,A,-2.3,A*58\n$IIRSA,10.5,A,-2.3,A*00\n$IIRSA,,A,,A*40\n";
    let lifted = lift_log(log);
    let ids: Vec<_> = lifted
        .iter()
        .filter_map(|(_, item)| match item {
            Lifted::Facts(facts) => Some(facts[0].source_id.clone()),
            Lifted::Rejected(_) => None,
        })
        .collect();
    assert_eq!(ids, vec!["nmea1", "nmea2"]);
}

#[test]
fn every_single_bit_checksum_flip_is_rejected() {
    let good = "$IIRSA,10.5,A,-2.3,A*58";
    let Lifted::Facts(_) = lift_sentence("nmea1", good) else {
        panic!("fixture");
    };
    let (payload, _) = good[1..].split_once('*').unwrap();
    for bit in 0..8 {
        let bad = format!("${payload}*{:02X}", xor_checksum(payload) ^ (1 << bit));
        match lift_sentence("nmea1", &bad) {
            Lifted::Rejected(Reject::BadChecksum { .. }) => {}
            other => panic!("bit {bit}: {other:?}"),
        }
    }
}
