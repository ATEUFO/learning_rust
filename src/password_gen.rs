use rand::RngExt;

pub fn password_gen() -> String {
    // creating an empty string , this String will contain our password
    let mut word = String::new();

    // make an instance of rng
    let mut rng = rand::rng();

    // this password length will be between 8 and 16
    let length = rng.random_range(8..=16);

    // list of allowed characters (in this case)
    let chars: Vec<char> =
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^éèç"
            .chars()
            .collect();

    for _ in 0..length {
        let random_char = chars[rng.random_range(0..chars.len())];
        word.push(random_char);
    }

    word
}
