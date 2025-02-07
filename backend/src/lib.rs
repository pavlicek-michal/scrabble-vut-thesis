pub mod trie;

use std::error::Error;
use std::fs;

use trie::TrieNode;

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    // print whole config
    println!("{:?}", config);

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