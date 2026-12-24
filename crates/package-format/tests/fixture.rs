#![allow(clippy::unwrap_used)]
use package_format::*;
use ring::{
    rand,
    signature::{Ed25519KeyPair, KeyPair},
};

#[test]
fn folder_and_file_share_one_canonical_list() {
    let key = Ed25519KeyPair::generate_pkcs8(&rand::SystemRandom::new()).unwrap();
    let pair = Ed25519KeyPair::from_pkcs8(key.as_ref()).unwrap();
    let bodies = [
        b"\0asm\x01\0\0\0".to_vec(),
        [b"LEVEL\0\0\0".as_slice(), &[0; 64], &1f32.to_le_bytes(), &[0; 6]].concat(),
        vec![0; COVER],
    ];
    let mut game = Game {
        slug: "test".into(),
        version: 1,
        title: "Test".into(),
        creator: "Maker".into(),
        description: String::new(),
        engine: 1,
        interface: [0, 4],
        wire: 0,
        seed: 1,
        argument: String::new(),
        files: bodies.iter().map(|b| Blob::of(b)).collect(),
    };
    let msg = game.message(pair.public_key().as_ref()).unwrap();
    assert_eq!(&msg[..8], b"RBIX\0\0\0\0");
    assert!(msg[44..].starts_with(
        br#"{"1":"test","2":1,"3":"Test","4":"Maker","5":"","6":1,"7":[0,4],"8":0,"9":1,"10":"","11":[["#
    ));
    let sign = || [&msg[..44], pair.sign(&msg).as_ref(), &msg[44..]].concat();
    let manifest = sign();
    assert_eq!(manifest, sign());
    let file = [manifest.clone(), bodies.concat()].concat();
    let release = Release::parse(&file[..length(&file).unwrap()]).unwrap();
    assert_eq!(release.game, game);
    assert_eq!(release.total(), file.len() as u64);
    let mut folder = std::collections::BTreeMap::new();
    folder.insert("manifest.rbix".to_owned(), manifest.clone());
    for bytes in bodies {
        folder.insert(hash(&bytes), bytes);
    }
    let mut cursor = manifest.len();
    for (i, b) in game.files.iter().enumerate() {
        let end = cursor + b.1 as usize;
        assert_eq!(folder[&b.0], file[cursor..end]);
        b.check(&file[cursor..end]).unwrap();
        Game::check_kind(i, &folder[&b.0]).unwrap();
        cursor = end;
    }
    for i in [0, 7, 9, 13, 44, 107, 110, manifest.len() - 1] {
        let mut bad = manifest.clone();
        bad[i] ^= 1;
        assert!(Release::parse(&bad).is_err());
    }
    for n in 0..manifest.len() {
        assert!(Release::parse(&manifest[..n]).is_err());
    }
    assert!(Release::parse(&file).is_err());
    for bad in ["..", "a/../b", "", &"A".repeat(64)] {
        game.files[0].0 = bad.into();
        assert!(game.message(pair.public_key().as_ref()).is_err());
    }
    game.files = release.game.files.clone();
    game.files[0].1 = 32 * 1024 * 1024 + 1;
    assert!(game.message(pair.public_key().as_ref()).is_err());
    game.files = release.game.files.clone();
    game.files[1].1 = 256 * 1024 * 1024 + 1;
    assert!(game.message(pair.public_key().as_ref()).is_err());
    game.files = release.game.files.clone();
    game.files[1].0 = game.files[0].0.clone();
    assert!(game.message(pair.public_key().as_ref()).is_err());
    game.files = release.game.files.clone();
    game.slug = "../run".into();
    assert!(game.message(pair.public_key().as_ref()).is_err());
    let mut huge = manifest;
    huge[8..12].fill(255);
    assert!(length(&huge).is_err());
    assert!(Game::check_kind(0, b"MZ\0\0").is_err());
}
