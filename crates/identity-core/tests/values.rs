use identity_core::{InvalidNickname, InvalidSecret, Nickname, Secret, Seed, visit_token};

#[test]
fn i07_the_token_depends_on_the_label_the_seed_and_the_attempt() {
    // Calculated outside this project: SHA-256 of the label, the seed and the attempt.
    let zeros = "A".repeat(43);
    let attempt: Secret = zeros.parse().expect("a valid secret");
    let seed = Seed::from_bytes([0; 32]);

    let token = visit_token(&seed, &attempt);

    assert_eq!(
        token.reveal(),
        "etsjmg176AyaBwNVw5yobAQGKbfdz_lSzYSauL6zjVk"
    );
    let other_seed = visit_token(&Seed::from_bytes([1; 32]), &attempt);
    assert_ne!(other_seed.reveal(), token.reveal());
    let other_attempt = visit_token(&seed, &token);
    assert_ne!(other_attempt.reveal(), token.reveal());
}

#[test]
fn i17_a_secret_has_only_its_canonical_text() {
    let valid = format!("{}8", "-_".repeat(21));
    let secret: Secret = valid.parse().expect("a valid secret");
    assert_eq!(secret.reveal(), valid);

    let invalid = [
        String::new(),
        "A".repeat(42),
        "A".repeat(44),
        format!("{}=", "A".repeat(43)),
        format!("{}B", "A".repeat(42)),
        format!("{}+", "A".repeat(42)),
        format!(" {}", "A".repeat(42)),
        format!("{}é", "A".repeat(41)),
    ];
    for text in invalid {
        let parsed = text.parse::<Secret>();
        assert_eq!(parsed.err(), Some(InvalidSecret), "{text:?}");
    }
}

#[test]
fn i17_a_nickname_is_accepted_as_written_or_refused() {
    let longest = "ã".repeat(30);
    for text in [
        "B",
        "Bia Lua",
        "José",
        "李雷",
        "Bia 🎲",
        "❤\u{fe0f}",
        longest.as_str(),
    ] {
        let nickname = text.parse::<Nickname>();
        let nickname = nickname.as_ref().map(Nickname::as_str);
        assert_eq!(nickname, Ok(text));
    }

    let too_long = "a".repeat(31);
    let invalid = [
        "",
        " ",
        " Bia",
        "Bia ",
        "\u{a0}Bia",
        "Bia\n",
        "Bi\ta",
        "Bi\0a",
        "Bi\u{7f}a",
        "Bi\u{85}a",
        "Bi\u{ad}a",
        "Bi\u{200b}a",
        "Bi\u{200d}a",
        "\u{202e}Bia",
        "Bi\u{2066}a",
        "\u{2800}",
        "\u{3164}",
        "Bi\u{feff}a",
        "Bi\u{e0041}a",
        too_long.as_str(),
    ];
    for text in invalid {
        let nickname = text.parse::<Nickname>();
        assert_eq!(nickname, Err(InvalidNickname), "{text:?}");
    }
}

#[test]
fn i21_debugging_shows_neither_secrets_nor_nicknames() {
    let secret: Secret = "A".repeat(43).parse().expect("a valid secret");
    let nickname: Nickname = "synthetic-marker".parse().expect("a valid nickname");
    let seed = Seed::from_bytes([7; 32]);

    let shown = format!("{secret:?} {:?} {seed:?} {nickname:?}", secret.digest());

    assert_eq!(shown, "Secret(..) SecretDigest(..) Seed(..) Nickname(..)");
}
