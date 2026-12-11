//! Prize Pikachu checks. Build with:
//!   rustc +stable --test --edition 2021 --cfg 'feature="celebi_natural"' \
//!     --cfg 'feature="prize"' --cfg 'feature="prizepikachu"' tests/prize.rs
#![allow(dead_code)]
extern crate alloc;

#[path = "../core/src/crystal/celebi_auto.rs"]
mod celebi_auto;
#[path = "../core/src/crystal/celebi_rng/mod.rs"]
mod celebi_rng;
#[path = "../core/src/crystal/celebi_session.rs"]
mod celebi_session;
#[path = "../core/src/crystal/celebi_trace.rs"]
mod celebi_trace;

use celebi_auto::*;

const PLAYER_ID: u16 = 17526;

/// A prize Pikachu as the game writes it: Lv25, Exp 15625, no stat Exp.
/// Stats are the real ones from a hardware purchase (HP 55, Atk 33, Def 24,
/// Spe 52, SpA 31, SpD 26), whose DVs work out to Atk 2, Def 9, Spe 4, Spc 3.
fn pikachu(dvs: [u8; 2], stats: [u16; 6]) -> PartyView {
    let mut slot = [0u8; 48];
    slot[0] = 25;
    slot[6..8].copy_from_slice(&PLAYER_ID.to_be_bytes());
    slot[8..11].copy_from_slice(&15_625u32.to_be_bytes()[1..]);
    slot[21] = dvs[0];
    slot[22] = dvs[1];
    slot[31] = 25;
    slot[34..36].copy_from_slice(&stats[0].to_be_bytes()); // HP
    slot[36..38].copy_from_slice(&stats[0].to_be_bytes()); // MaxHP
    for (i, v) in stats[1..].iter().enumerate() {
        slot[38 + 2 * i..40 + 2 * i].copy_from_slice(&v.to_be_bytes());
    }
    PartyView {
        count: 2,
        species: [131, 25, 0xff, 0, 0, 0],
        slot,
        player_id: PLAYER_ID,
        coins: 7777,
        text: 0,
    }
}
// HP, Atk, Def, Spe, SpA, SpD (stored order after HP).
const REAL: [u16; 6] = [55, 33, 24, 52, 31, 26];

#[test]
fn real_hardware_pikachu_reads_as_its_dvs_and_not_shiny() {
    let p = pikachu([0x29, 0x43], REAL);
    assert_eq!(prize_dvs(&p, 1), Ok([0x29, 0x43]));
    assert!(!celebi_rng::shiny(0x29, 0x43));
}

#[test]
fn shiny_dvs_are_rejected_when_the_stats_belong_to_other_dvs() {
    // The false stop: shiny DVs next to this Pikachu's real stats.
    let p = pikachu([0x2a, 0xaa], REAL);
    assert_eq!(prize_dvs(&p, 1), Err("Prize data inconsistent"));
}

#[test]
fn a_real_shiny_with_matching_stats_is_accepted() {
    // DVs 2A AA at Lv25: HP DV 0, Atk 2, Def/Spe/Spc 10.
    let stats = [
        gen2_stat(35, 0, 25, true),
        gen2_stat(55, 2, 25, false),
        gen2_stat(30, 10, 25, false),
        gen2_stat(90, 10, 25, false),
        gen2_stat(50, 10, 25, false),
        gen2_stat(40, 10, 25, false),
    ];
    assert_eq!(stats, [52, 33, 25, 55, 35, 30]);
    let p = pikachu([0x2a, 0xaa], stats);
    assert_eq!(prize_dvs(&p, 1), Ok([0x2a, 0xaa]));
    assert!(celebi_rng::shiny(0x2a, 0xaa));
}

#[test]
fn stale_or_foreign_slots_are_rejected() {
    let good = pikachu([0x29, 0x43], REAL);
    // Party count not yet increased.
    assert_eq!(prize_dvs(&good, 2), Err("Party changed unexpectedly"));
    // Another trainer's ID.
    let mut p = good;
    p.player_id = 1;
    assert_eq!(prize_dvs(&p, 1), Err("Prize data inconsistent"));
    // Exp of a Pikachu that has battled.
    let mut p = good;
    p.slot[10] = p.slot[10].wrapping_add(10);
    assert_eq!(prize_dvs(&p, 1), Err("Prize data inconsistent"));
    // Stat Exp present.
    let mut p = good;
    p.slot[12] = 1;
    assert_eq!(prize_dvs(&p, 1), Err("Prize data inconsistent"));
    // Wrong species in the party list or the slot.
    let mut p = good;
    p.species[1] = 137;
    assert_eq!(prize_dvs(&p, 1), Err("Wrong prize received"));
    let mut p = good;
    p.slot[31] = 26;
    assert_eq!(prize_dvs(&p, 1), Err("Wrong prize received"));
}

#[test]
fn prize_prompts_are_recognised_from_tiles() {
    fn tiles(rows: &[&str]) -> [u8; 360] {
        let mut t = [0x7fu8; 360];
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.bytes().enumerate() {
                t[r * 20 + c] = match ch {
                    b'A'..=b'Z' => ch - b'A' + 0x80,
                    b'a'..=b'z' => ch - b'a' + 0xa0,
                    _ => 0x7f,
                };
            }
        }
        t
    }
    let menu = tiles(&["PIKACHU    2222", "PORYGON    5555", "LARVITAR   8888", "CANCEL", "Which prize would", "you like"]);
    assert_eq!(prize_text_flags(&menu) & (PT_MENU | PT_ASK), PT_MENU | PT_ASK);
    let confirm = tiles(&["YES", "NO", "OK so you wanted", "a PIKACHU"]);
    assert_eq!(prize_text_flags(&confirm) & (PT_CONFIRM | PT_YESNO), PT_CONFIRM | PT_YESNO);
    let nick = tiles(&["Give a nickname to", "the PIKACHU you"]);
    assert_eq!(prize_text_flags(&nick) & (PT_NICKNAME | PT_YESNO), PT_NICKNAME);
    // The second box seen on hardware: no "nickname" left on screen.
    let received = tiles(&["YES", "NO", "the PIKACHU you", "received"]);
    assert_eq!(prize_text_flags(&received) & (PT_NICKNAME | PT_CONFIRM | PT_YESNO), PT_YESNO);
    let naming = tiles(&["PIKACHU S", "NICKNAME", "A B C D E F G H I"]);
    assert_ne!(prize_text_flags(&naming) & PT_NAMING, 0);
}
