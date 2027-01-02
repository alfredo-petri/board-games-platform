use session_core::{InvalidReference, Reference};

const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn digest(text: &str) -> Result<String, InvalidReference> {
    let reference: Reference = text.parse()?;
    let digest = reference.digest();
    let bytes = digest.as_bytes().iter();
    Ok(bytes.map(|byte| format!("{byte:02x}")).collect())
}

#[test]
fn s01_the_digest_is_the_sha_256_of_the_decoded_bytes() {
    let vectors = [
        (
            "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
            "66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925",
        ),
        (
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8",
            "630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd",
        ),
        (
            "__________________________________________8",
            "af9613760f72635fbdb44a5a0a63c39f12af30f950a6ee5c971be188e89c4051",
        ),
    ];

    for (text, expected) in vectors {
        assert_eq!(digest(text).as_deref(), Ok(expected), "{text}");
    }
}

#[test]
fn s14_the_last_character_must_have_zero_padding_bits() {
    let prefix = "A".repeat(42);

    let accepted: String = ALPHABET
        .chars()
        .filter(|last| digest(&format!("{prefix}{last}")).is_ok())
        .collect();

    assert_eq!(accepted, "AEIMQUYcgkosw048");
}

#[test]
fn s14_only_the_canonical_unpadded_text_is_read() {
    let valid = "A".repeat(43);
    let invalid = [
        String::new(),
        "AAAA".to_owned(),
        "A".repeat(42),
        "A".repeat(44),
        format!("{valid}="),
        format!(" {valid}"),
        format!("{valid} "),
        format!("{valid}\n"),
        format!("{valid},{valid}"),
        format!("{valid}, {valid}"),
        format!("+{}", "A".repeat(42)),
        format!("/{}", "A".repeat(42)),
        format!("{}=", "A".repeat(42)),
        // 43 bytes, but not 43 characters.
        format!("é{}", "A".repeat(41)),
    ];

    for text in invalid {
        assert_eq!(digest(&text), Err(InvalidReference), "{text:?}");
    }
}

#[test]
fn s19_debugging_shows_neither_the_reference_nor_its_digest() {
    let text = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
    let reference: Reference = text.parse().expect("a valid reference");

    assert_eq!(format!("{reference:?}"), "Reference(..)");
    assert_eq!(format!("{:?}", reference.digest()), "ReferenceDigest(..)");
}
