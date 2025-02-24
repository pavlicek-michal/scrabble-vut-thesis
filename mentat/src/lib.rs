pub mod trie;

use std::error::Error;
use std::fs;

use trie::{TrieNode, TrieNodeHash};

use sysinfo::{System, SystemExt};


pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    // print whole config
    let mut system = System::new_all();
    
    // Refresh system info to get updated stats
    system.refresh_all();
    
    // Print memory usage
    let used_memory = system.available_memory();   // in kB
    
    println!("Used memory: {} kB", used_memory);

    // read dict file (config.dict_path)
    let dict_file = fs::read_to_string(config.dict_path)?;
    let mut trie_root = TrieNode::new();

    /* start timer */
    let start = std::time::Instant::now();

    for word in dict_file.lines() {
        // word to uppercase
        let word = word.to_uppercase();

        trie_root.insert(word.as_str());
    }

    println!("Length of dictionary: {}", trie_root.len());
    println!("Has {} childless nodes", trie_root.count_childless_nodes());
    println!("Has {} unused pointers", trie_root.count_unused_pointers());
    println!("Has {} used pointers", trie_root.count_used_pointers());

    system.refresh_all();
    let updated_used_memory = system.available_memory();   // in kB
    println!("Memory used after loading dictionary: {} kB", updated_used_memory);
    println!("Memory used: {} MB", (used_memory - updated_used_memory) / 1000);

    /* end timer */
    let elapsed = start.elapsed();
    println!("Elapsed: {:?}", elapsed);

    Ok(())
}


#[derive(Debug)]
pub struct Config {
    pub dict_path: String
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let dict_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a dict file path")
        };
        
        Ok(Config {dict_path})
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn case_sensitive() {   
    }
}