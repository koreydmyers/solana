use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

pub fn kye_fee_pubkey() -> Pubkey {
    Pubkey::from_str("H4agcx96e4dNZqLq6i6LfCPyAfj8UG7UQzrZEswARNU6").expect("invalid pubkey")
}
