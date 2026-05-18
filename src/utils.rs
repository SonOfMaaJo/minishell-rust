pub fn strlen(input: &str) -> usize {
    let string = String::from(input);
    string.len()
}

#[test]
fn test_zeros () {
    assert_eq!(strlen("je suis un dev"), 5);
}
