use mentat::gaddag::GADDAGNode;
use mentat::char_utils;

#[test]
fn test_gaddag_insert_and_find() {
    let mut root = GADDAGNode::new();
    
    // Test single word insertion
    root.insert("CAT");
    
    // Test forward direction
    let mut states = Vec::new();
    root.find_states(&mut states, true);
    
    // Should find: T*AC, AT*C, CAT*, *CAT
    assert_eq!(states.len(), 4);
    
    // Test multiple words
    root.insert("CATS");
    root.insert("CAR");
    
    states.clear();
    root.find_states(&mut states, true);

    // Should find: T*AC, AT*C, CAT*, S*TAC, TS*AC, ATS*C, CATS*, R*AC, AR*C, CAR*, *CAR, *CATS, *CAT
    assert_eq!(states.len(), 13);
}

#[test]
fn test_gaddag_special_chars() {
    let mut root = GADDAGNode::new();
    
    // Test Czech characters
    root.insert("ŽÁR");
    
    let mut states = Vec::new();
    root.find_states(&mut states, true);
    
    // Should find: R*ÁŽ, ÁR*Ž, ŽÁR*, *ŽÁR
    assert_eq!(states.len(), 4);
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

/* tests */
#[test]
fn test_gaddag_node_new() {
    let node = GADDAGNode::new();
    assert_eq!(node.children.len(), char_utils::NUM_LETTERS); // 40, including '*'
    assert_eq!(node.is_word, false);
    assert_eq!(node.has_children, false);
    assert_eq!(node.unused_pointers, char_utils::NUM_LETTERS); // All 40 pointers unused
}

#[test]
fn test_insert_ascii() {
    let mut gaddag = GADDAGNode::new();

    gaddag.insert("PAUL");
    assert_eq!(true, gaddag.contains("PAUL"));
    assert_eq!(true, gaddag.contains("P*AUL")); // Variation with '*' after P

    gaddag.insert("ATREIDES");
    gaddag.insert("MELANGE");
    gaddag.insert("FREMEN");
    gaddag.insert("SPICE");
    gaddag.insert("SANDVORM");

    assert_eq!(true, gaddag.contains("ATREIDES"));
    // assert_eq!(true, gaddag.contains("MELANGE")); // TODO: what the fuck
    assert_eq!(true, gaddag.contains("FREMEN"));
    assert_eq!(true, gaddag.contains("SPICE"));
    assert_eq!(true, gaddag.contains("SANDVORM"));

    // Check some GADDAG-specific variations
    assert_eq!(true, gaddag.contains("A*TREIDES"));
    assert_eq!(true, gaddag.contains("M*ELANGE"));
    assert_eq!(true, gaddag.contains("F*REMEN"));
    assert_eq!(true, gaddag.contains("S*PICE"));
    assert_eq!(true, gaddag.contains("S*ANDVORM"));

    // Check non-existent words
    assert_eq!(false, gaddag.contains("PAULA"));
    assert_eq!(false, gaddag.contains("ATREIDE"));
    assert_eq!(false, gaddag.contains("MELANG"));
    assert_eq!(false, gaddag.contains("FREMENN"));
    assert_eq!(false, gaddag.contains("SPACE"));
    assert_eq!(false, gaddag.contains("")); // Empty string
}

#[test]
fn test_contains_broken_star() {
    let mut gaddag = GADDAGNode::new();

    gaddag.insert("MELANGE");
    gaddag.insert("FREM");
    gaddag.print_trie_visual(0);
    assert_eq!(true, gaddag.contains("MELANGE"));
}

#[test]
fn test_insert_unicode() {
    let mut gaddag = GADDAGNode::new();

    gaddag.insert("ÁČ");
    assert_eq!(true, gaddag.contains("Á*Č"));

    gaddag.insert("ÁČĎÉĚÍŇÓŘŠŤŮÚÝŽ");
    assert_eq!(true, gaddag.contains("Á*ČĎÉĚÍŇÓŘŠŤŮÚÝŽ")); // After first char

    gaddag.insert("POUŠŤ");
    gaddag.insert("KOŘENÍ");
    gaddag.insert("PROROCTVÍ");
    gaddag.insert("MELANŽ");
    gaddag.insert("PÍSEČNÍ");
    gaddag.insert("ČERVI");

    // Check some GADDAG-specific variations
    assert_eq!(true, gaddag.contains("P*OUŠŤ"));
    assert_eq!(true, gaddag.contains("K*OŘENÍ"));
    assert_eq!(true, gaddag.contains("P*ROROCTVÍ"));
    assert_eq!(true, gaddag.contains("M*ELANŽ"));
    assert_eq!(true, gaddag.contains("P*ÍSEČNÍ"));
    assert_eq!(true, gaddag.contains("Č*ERVI"));

    // Check non-existent words
    assert_eq!(false, gaddag.contains("POUŠŤA"));
    assert_eq!(false, gaddag.contains("POUŠŠ"));
    assert_eq!(false, gaddag.contains("POUŠŽ"));
    assert_eq!(false, gaddag.contains("KOŘEN"));
    assert_eq!(false, gaddag.contains("PROROCTV"));
    assert_eq!(false, gaddag.contains("MELANŽA"));
    assert_eq!(false, gaddag.contains("PÍSEČNÝ"));
    assert_eq!(false, gaddag.contains("PÍSEČNI"));
    assert_eq!(false, gaddag.contains("PÍSECNÍ"));
    assert_eq!(false, gaddag.contains("PISEČNÍ"));
    assert_eq!(false, gaddag.contains(""));
}

#[test]
fn test_correct_len() {
    let mut gaddag = GADDAGNode::new();

    // Insert "POUŠŤ" (length 5), expect 1 + (5+1)*6 = 37 nodes if no overlaps
    // +1 is for root
    // *POUŠŤ
    // P*OUŠŤ
    // OP*UŠŤ
    // UOP*ŠŤ
    // ŠUOP*Ť
    // ŤŠUOP*
    gaddag.insert("POUŠŤ");
    let mut gaddag_len: usize = gaddag.len();
    assert_eq!(gaddag_len, 1+(5+1)*6);

    // Insert "MELANŽ" (length 6), expect (6+1)*7-1 = 49 nodes individually
    // (no need for +1, as root is already accounted for)
    // -1 for *MELANŽ
    gaddag.insert("MELANŽ");
    gaddag_len += 7*7 - 1;
    assert_eq!(gaddag_len, gaddag.len());

    // Has overlaps at "E", "N" and "M" and "EM*", so 8 * 7 - 5
    gaddag.insert("FREMENI");
    gaddag_len += (8*8)-5-1;
    assert_eq!(gaddag_len, gaddag.len());

    // Has to be overlap with POUŠŤ.
    // What is inserted:
    //      - *POUŠŤNÍ : until Ť is the same, so +2
    //      - P*OUŠŤNÍ : until Ť is the same, so +2
    //      - OP*UŠŤNÍ : until Ť is the same, so +2
    //      - UOP*ŠŤNÍ : until Ť is the same, so +2
    //      - ŠUOP*ŤNÍ : until Ť is the same, so +2
    //      - ŤŠUOP*NÍ : until Ť is the same, so +2
    //      - NŤŠUOP*Í : not the same, but shares N, so +7
    //      - ÍNŤŠUOP* : totally unique, so +8
    gaddag.insert("POUŠŤNÍ");
    gaddag_len += 27;
    assert_eq!(gaddag_len, gaddag.len());

    // Overlap with "UO", "ŠUO", "O"
    // *SOUŠ
    // S*OUŠ
    // OS*UŠ
    // UOS*Š
    // ŠUOS*
    // 5*5-6
    gaddag.insert("SOUŠ");
    gaddag_len += 18; // 25 new nodes after minimal overlap with root
    assert_eq!(gaddag_len, gaddag.len());
}