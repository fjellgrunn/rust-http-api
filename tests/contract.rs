fn rows() -> Vec<fjell_types::Item> {
    fjell_types::loads(include_str!("../fixtures/items.json")).unwrap()
}
use fjell_http_api::{IdType, Response, Route, Segment};
use fjell_types::Result;
fn route() -> Result<Route> {
    Route::new(vec![
        Segment::new("accounts", "account", IdType::Text)?,
        Segment::new("statements", "statement", IdType::Text)?,
        Segment::new("entries", "entry", IdType::Number)?,
    ])
}

#[test]
fn paths_are_root_first_and_typed() -> Result<()> {
    let r = route()?;
    let entry = rows()[2].key().clone();
    let path = "/accounts/acct-7/statements/2026-11/entries/0";
    assert_eq!(r.path(&entry)?, path);
    assert_eq!(r.parse(path)?, entry);
    for suffix in ["-0", "00", "+1", "1.0", "1/2", "%2f", "9007199254740992"] {
        assert!(
            r.parse(&format!("{}{suffix}", &path[..path.len() - 1]))
                .is_err()
        );
    }
    assert!(
        r.path(&entry.parent().unwrap().child("entry", "0")?)
            .is_err()
    );
    assert!(r.parse("/accounts/x").is_err());
    Ok(())
}

#[test]
fn private_responses_and_bad_coordinates() -> Result<()> {
    assert_eq!(Response::HEADERS[1], ("Cache-Control", "private, no-store"));
    assert_eq!(Response::empty(404).body, "");
    let r = route()?;
    assert!(Route::new(vec![]).is_err());
    assert!(r.path(rows()[0].key()).is_err());
    assert!(
        r.parse("/accounts/../statements/2026-11/entries/0")
            .is_err()
    );
    for pk in [-9007199254740991_i64, 9007199254740991] {
        let k = rows()[1].key().child("entry", pk)?;
        assert_eq!(r.parse(&r.path(&k)?)?, k);
    }
    Ok(())
}
