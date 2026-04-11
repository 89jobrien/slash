use slash_lib::parser::parse;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let input = args[1..].join(" ");
    match parse(&input) {
        Ok(program) => println!("{:#?}", program),
        Err(e) => {
            eprintln!("parse error: {:?}", e);
            std::process::exit(1);
        }
    }
}
