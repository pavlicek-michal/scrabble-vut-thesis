use mentat::trie::TrieNode;
use mentat::char_utils;

/* tests */
#[test]
fn test_trie_node_new() {
    let node = TrieNode::new();
    assert_eq!(node.children.len(), char_utils::NUM_LETTERS);
    assert_eq!(node.is_word, false);
}

#[test]
fn test_insert_ascii() {
    let mut trie = TrieNode::new();

    trie.insert("PAUL");
    assert_eq!(true, trie.contains("PAUL"));
    
    trie.insert("ATREIDES");
    trie.insert("MELANGE");
    trie.insert("FREMEN");
    trie.insert("SPICE");
    trie.insert("SANDVORM");

    assert_eq!(true, trie.contains("PAUL"));
    assert_eq!(true, trie.contains("ATREIDES"));
    assert_eq!(true, trie.contains("MELANGE"));
    assert_eq!(true, trie.contains("FREMEN"));
    assert_eq!(true, trie.contains("SPICE"));
    assert_eq!(true, trie.contains("SANDVORM"));

    assert_eq!(false, trie.contains("PAULA"));
    assert_eq!(false, trie.contains("ATREIDE"));
    assert_eq!(false, trie.contains("MELANG"));
    assert_eq!(false, trie.contains("FREMENN"));
    assert_eq!(false, trie.contains("SPACE"));
}

#[test]
fn test_insert_unicode() {
    let mut trie = TrieNode::new();

    trie.insert("ÁČĎÉĚÍŇÓŘŠŤŮÚÝŽ");
    assert_eq!(true, trie.contains("ÁČĎÉĚÍŇÓŘŠŤŮÚÝŽ"));

    trie.insert("POUŠŤ");
    trie.insert("KOŘENÍ");
    trie.insert("PROROCTVÍ");
    trie.insert("MELANŽ");
    trie.insert("PÍSEČNÍ");
    trie.insert("ČERVI");

    assert_eq!(true, trie.contains("POUŠŤ"));
    assert_eq!(true, trie.contains("KOŘENÍ"));
    assert_eq!(true, trie.contains("PROROCTVÍ"));
    assert_eq!(true, trie.contains("MELANŽ"));
    assert_eq!(true, trie.contains("PÍSEČNÍ"));
    assert_eq!(true, trie.contains("ČERVI"));

    assert_eq!(false, trie.contains("POUŠŤA"));
    assert_eq!(false, trie.contains("POUŠŠ"));
    assert_eq!(false, trie.contains("POUŠŽ"));
    assert_eq!(false, trie.contains("KOŘEN"));
    assert_eq!(false, trie.contains("PROROCTV"));
    assert_eq!(false, trie.contains("MELANŽA"));
    assert_eq!(false, trie.contains("PÍSEČNÝ"));
    assert_eq!(false, trie.contains("PÍSEČNI"));
    assert_eq!(false, trie.contains("PÍSECNÍ"));
    assert_eq!(false, trie.contains("PISEČNÍ"));
    assert_eq!(false, trie.contains(""));

}

#[test]
fn test_correct_len() {
    let mut trie = TrieNode::new();

    trie.insert("POUŠŤ");
    trie.insert("POUŠTI");
    trie.insert("POUŠTNÍ");
    trie.insert("POUŠTĚ");
    trie.insert("POUŠTÍM");


    // trie should have 13 nodes:
    //      root, P, O, U, Š, Ť, T, I, N, Í, Ě, Í, M
    let mut trie_len: usize = trie.len();
    assert_eq!(trie_len, 13);

    // now, no optimizations are present, so since
    // SOUŠ starts with S, it should insert all new letters
    // => trie length should get increased by 4
    trie.insert("SOUŠ");
    trie_len += 4;
    assert_eq!(trie_len, trie.len());


    // ensure that adding "ČERV" then "ČERVI"
    // only appends "I" to the end of "V", therefore
    // increasing trie length by 1
    trie.insert("ČERV");
    trie_len += 4;
    assert_eq!(trie_len, trie.len());

    trie.insert("ČERVI");
    trie_len += 1;
    assert_eq!(trie_len, trie.len());
}


#[test]
fn test_minimize() {
    let mut trie = TrieNode::new();
    trie.insert("POUŠŤ");
    trie.insert("POUŠTI");
    trie.insert("SOUŠŤ");

    // let original_len = trie.len();
    // let minimized = trie.minimize();

    // assert!(minimized.contains("POUŠŤ"));
    // assert!(minimized.contains("POUŠTI"));
    // assert!(minimized.contains("SOUŠŤ"));
    // assert!(!minimized.contains("POUŠ"));
    
    // let minimized_len = minimized.len();
    // println!("Original nodes: {}, Minimized nodes: {}", original_len, minimized_len);
    // assert!(minimized_len < original_len); // Should have fewer nodes
}