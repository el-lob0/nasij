use proc_macro2::TokenStream;
use proc_macro2;

/* 
 
 NOTE: Example macro input:

nasijate {

match Tokens with {
-> Variant1 [ pattern1 ],
-> Variant2 [ pattern2 ],
etc...

}

[] -> Sequence of characters
&  -> AND operator (for multiple characters)
|  -> OR operator (for a single character)

example pattern:
[upper_letter, letter & number, ":", letter & number ]


 NOTE: This should match anything with:

 -> an uppercase letter 
  -> followed by a string of lettersORnumbers 
     -> followed by a `:` 
       -> followed by a string of lettersORnumbers 

 */


// Struct that will have the patterns index mirrored respectively with their enum variant name
struct Enum {
    Name: String,
    Variants: Vec<String>,
    Patterns: Vec<Expr>,
}


enum Token {

    Name(String),
    VariantName(String),
    OpenDef(),
    CloseDef(),
    StringPattern(String),
    Pattern(Vec<Expr>),
    ALLLetters(),
    UpperLetter(),
    LowerLetter(),
    InvalidKeyword(String),

    // other patterns to recognize ...
}

enum Tokens {
    TokenVec(Vec<Token>),
    Error(String),
}



// a pattern is a vec of expressions

enum Expr {
    OrExpr(Vec<Token>),
    AndExpr(Vec<Token>),
}



// takes the rust parsed token stream and turns it into tokens that i can work with 
fn normalize_input(input: TokenStream) -> Tokens {
    
    let mut stringified = input
        .into_iter()
        .map(|t| t.to_string())
        .collect::<Vec<_>>()
        .join(" ");

    let mut i: usize = 0;
    let s = stringified.len();
    let mut tokens = Vec::new();
    let mut string = String::new();
    let mut word = String::new();
    let mut in_str = false;
    let mut ch = '\0';
    while i < s {

        ch = stringified.remove(0);
        match ch {
            ' ' | '\n' => if ch == '\n' && in_str { return Tokens::Error("Cannot read a newline byte in a string pattern. Please replace it with `\\n`.".to_string()) },

             // WARNING: CHECK OF in_str IN ALL THE CASES (i forgor to)
            '@' => if !word.is_empty() { tokens.push(Token::Name(word.clone())); },

            '[' => {
                    let (pattern, new_i) = collect_pattern(&mut stringified, &mut i); 
                    tokens.push(Token::Pattern(pattern)); i = new_i - 1;
                },
            '{' => tokens.push(Token::OpenDef()),
            '}' => tokens.push(Token::CloseDef()),
            
            '-' => {
                if !word.is_empty() { tokens.push(Token::Name(word.clone())); } else {
                    ch = stringified.remove(0);
                    if ch != '>' { return Tokens::Error("Invalid token `>`".to_string()) }
                    }
                },
            _ => { if in_str {string.push(ch);} else {word.push(ch);} },
        }
        i += 1;
    }
    Tokens::TokenVec(tokens)
}


fn match_keyword( word: String ) -> Token {
    

}

fn collect_pattern( pattern_str: &String, i: &usize) -> (Vec<Expr>, usize) {
    let mut pattern = Vec::new();
    let mut new_i = *i;
    let mut ch = pattern_str.chars().next().expect("END AT COLLECT PATTERN");
    loop {
        match ch {
            ']' => { return (pattern, new_i) },
            ',' => ,
            '"' => if in_str {string.push(); string.clear(); in_str = false;} else {in_str = true;} ,

        }
        new_i+=1;
    }
}

// builds the ENUM struct using the tokens as input
fn extract_variants(input: Vec<Token>) -> Enum {
    return

}


// generate pattern matching loop
fn match_pattern(pattern) {
    // havent fleshed this out yet, ill think about how it'll work
}


// build the struct containing the vec of caught variants and uncaught _



// .... 















