use {project_name}::{add, hello};

#[test]
fn test_hello_integration() {
    let result = hello();
    assert!(result.contains("Hello"));
}

#[test]
fn test_add_integration() {
    assert_eq!(add(10, 20), 30);
    assert_eq!(add(0, 0), 0);
    assert_eq!(add(-5, 5), 0);
}