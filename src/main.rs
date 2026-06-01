use std::{
    collections::HashMap,
    io::{self, Write},
};

struct TextStats {
    word_count: usize,
    char_count: usize,
    sentence_count: usize,
    unique_words: usize,
}

fn analyze_text(input: &str) -> TextStats {
    let mut stats = TextStats {
        word_count: 0,
        char_count: 0,
        sentence_count: 0,
        unique_words: 0,
    };

    let mut unique_words: HashMap<String, usize> = HashMap::new();
    for word in input.split_whitespace() {
        stats.word_count += 1;
        stats.char_count += word.chars().count();

        let word = word.trim_end_matches(&['.', '!', '?']).to_lowercase();
        match unique_words.get(&word) {
            Some(w) => unique_words.insert(word, w + 1),
            None => {
                stats.unique_words += 1;
                unique_words.insert(word, 1)
            }
        };
    }

    for _ in input.split(&['.', '!', '?']) {
        stats.sentence_count += 1;
    }

    return stats;
}

fn update_str(input: &str, search: &str, replace: &str) -> String {
    let mut updated_input: Vec<String> = vec![];
    for word in input.split_whitespace() {
        let sanitised_word = word.trim_end_matches(&['.', '!', '?']).to_lowercase();
        if sanitised_word == search {
            updated_input.push(String::from(replace));
        } else {
            updated_input.push(String::from(word));
        }
    }

    return updated_input.join(" ");
}
fn run_find_and_replace(input: &str) {
    let search_str = get_user_input("Enter what you want to search : ");
    let replace_str = get_user_input(&format!(
        "Enter what you want to replace '{}' with : ",
        search_str
    ));

    println!();
    println!("{}", update_str(input, &search_str, &replace_str));
}

fn run_to_upper_case(input: &str) {
    println!();
    println!("{}", input.to_uppercase());
}

fn run_to_lower_case(input: &str) {
    println!();
    println!("{}", input.to_lowercase());
}

fn run_to_title_case(input: &str) {
    let mut title_cased = vec![];
    for word in input.split_whitespace() {
        let mut title_cased_word = String::from("");
        let mut ctr = 0;
        for ch in word.chars() {
            if ctr == 0 {
                title_cased_word = format!("{}{}", title_cased_word, ch.to_uppercase().to_string());
            } else {
                title_cased_word = format!("{}{}", title_cased_word, ch.to_string());
            }
            ctr += 1;
        }

        title_cased.push(title_cased_word);
    }

    println!();
    println!("{}", title_cased.join(" "));
}

fn run_masking(input: &str) {
    let mask_str = get_user_input("Enter the word you want to mask : ");

    let mut stars = String::new();
    for _ in mask_str.chars() {
        stars.push('*');
    }
    println!("{}", update_str(input, &mask_str, &stars));
}

fn get_user_input(prompt: &str) -> String {
    println!("");
    print!("{}", prompt);
    io::stdout().flush().unwrap_or(());
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input.truncate(input.trim_end().len());
    return input;
}

fn greet_user() {
    println!("");
    println!("================================================");
    println!("||                * * * * *                    ||");
    println!("|| Welcome to the text analyzer cli interface  ||");
    println!("||                * * * * *                    ||");
    println!("================================================");
    return;
}

fn show_formatting_options() {
    println!("");
    println!("================================================");
    println!("The below options are available to format the text");
    println!("================================================");
    println!("a - Find and Replace");
    println!("b - To Lowercase");
    println!("c - To Uppercase");
    println!("d - To Titlecase");
    println!("e - Word Masking");
    println!("f - Exit");
    println!("================================================");
    return;
}
fn main() {
    greet_user();
    let user_input = get_user_input("Please enter text: ");
    analyze_text(&user_input);

    loop {
        show_formatting_options();
        let input =
            get_user_input("Enter an option to select the respective option - a, b, c... : ");

        match input.as_str() {
            "a" => run_find_and_replace(&user_input),
            "b" => run_to_lower_case(&user_input),
            "c" => run_to_upper_case(&user_input),
            "d" => run_to_title_case(&user_input),
            "e" => run_masking(&user_input),
            "f" => break,
            _ => (),
        };
    }
}
