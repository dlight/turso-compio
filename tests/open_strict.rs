use std::path::PathBuf;

#[test]
fn open_strict_round_trip_on_io_uring() {
    let path = PathBuf::from(format!(
        "/tmp/opencode/turso-compio-strict-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let value = compio::runtime::Runtime::new().unwrap().block_on(async {
        let mut conn = turso_compio::open_strict(&path).await.unwrap();
        conn.execute("CREATE TABLE t (x TEXT PRIMARY KEY, y INTEGER)", ())
            .await
            .unwrap();
        conn.execute("INSERT INTO t VALUES (?1, ?2)", ("a", 7i64))
            .await
            .unwrap();
        let mut rows = conn
            .query("SELECT y FROM t WHERE x = ?1", ("a",))
            .await
            .unwrap();
        match rows.next().await.unwrap() {
            Some(row) => match row.get_value(0).unwrap() {
                turso::Value::Integer(v) => v,
                other => panic!("unexpected value {other:?}"),
            },
            None => panic!("no row"),
        }
    });
    assert_eq!(value, 7);
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("db-wal"));
}
