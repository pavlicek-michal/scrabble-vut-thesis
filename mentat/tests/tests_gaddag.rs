use mentat::gaddag::GADDAGNode;

#[test]
fn test_gaddag_insert_and_find() {
    let mut root = GADDAGNode::new();
    
    // Test single word insertion
    root.insert("CAT");
    
    // Test forward direction
    let mut states = Vec::new();
    root.find_states(&mut states, true);
    
    // Should find: T*AC, AT*C, CAT*
    assert_eq!(states.len(), 3);
    
    // Test multiple words
    root.insert("CATS");
    root.insert("CAR");
    
    states.clear();
    root.find_states(&mut states, true);

    // Should find: T*AC, AT*C, CAT*, S*TAC, TS*AC, ATS*C, CATS*, R*AC, AR*C, CAR*
    assert_eq!(states.len(), 10);
}

#[test]
fn test_gaddag_special_chars() {
    let mut root = GADDAGNode::new();
    
    // Test Czech characters
    root.insert("ŽÁR");
    
    let mut states = Vec::new();
    root.find_states(&mut states, true);
    
    // Should find: R*ÁŽ, ÁR*Ž, ŽÁR*
    assert_eq!(states.len(), 3);
}

#[test]
fn test_empty_gaddag() {
    let root = GADDAGNode::new();
    
    let mut states = Vec::new();
    root.find_states(&mut states, true);
    
    assert_eq!(states.len(), 0);
}

#[test]
#[should_panic(expected = "Invalid character: $")]
fn test_invalid_character_end() {
    let mut root = GADDAGNode::new();
    root.insert("CAT$");
}

#[test]
#[should_panic(expected = "Invalid character: @")]
fn test_invalid_character_start() {
    let mut root = GADDAGNode::new();
    root.insert("@CAT");
}

#[test]
#[should_panic(expected = "Invalid character: #")]
fn test_invalid_character_middle() {
    let mut root = GADDAGNode::new();
    root.insert("C#T");
} 