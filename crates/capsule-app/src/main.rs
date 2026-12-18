fn main() {
    let sample = "level=error user=alex@example.com ip=192.0.2.8 message=timeout";
    match capsule_app::process(sample, "demo") {
        Ok(capsule) => println!("{}", capsule_export::json(&capsule).expect("serialize")),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}
