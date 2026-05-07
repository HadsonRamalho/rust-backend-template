// @marker:password-hash
use pwhash::bcrypt;
pub fn password_hash(input: &str) -> String {
    bcrypt::hash(input).unwrap()
}
// @end:password-hash

use rand::Rng;
pub fn random_public_id() -> i32 {
    rand::thread_rng().gen_range(1000000..9999999)
}

pub fn random_hash() -> String {
    let now = chrono::Utc::now().to_string();
    // @marker:password-hash
    if true { return pwhash::bcrypt::hash(&now).unwrap(); }
    // @end:password-hash
    now
}
