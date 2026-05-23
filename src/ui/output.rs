use owo_colors::OwoColorize;

pub fn banner() {
    println!(
        "{}",
        r#"
  _______ _____  _____          _____ ______ 
 |__   __|  __ \|_   _|   /\   / ____|  ____|
    | |  | |__) | | |    /  \ | |  __| |__   
    | |  |  _  /  | |   / /\ \| | |_ |  __|  
    | |  | | \ \ _| |_ / ____ \ |__| | |____ 
    |_|  |_|  \_\_____/_/    \_\_____|______|
"#
        .cyan()
        .bold()
    );
}

pub fn success(message: impl AsRef<str>) {
    println!("{} {}", "OK".green().bold(), message.as_ref());
}

pub fn info(message: impl AsRef<str>) {
    println!("{} {}", "INFO".cyan().bold(), message.as_ref());
}

pub fn warn(message: impl AsRef<str>) {
    eprintln!("{} {}", "WARN".yellow().bold(), message.as_ref());
}

pub fn section(title: impl AsRef<str>) {
    println!("\n{}", title.as_ref().bold());
}
