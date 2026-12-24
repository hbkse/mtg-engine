//! Commander 2017 (C17) colourless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::turn::Step;

use mtg_engine::*;

/// Bloodforged Battle-Axe: +2/+0; combat damage to a player makes an
/// unattached copy, whose own ability makes more.
#[test]
fn bloodforged_battle_axe() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BLOODFORGED_BATTLE_AXE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 2));
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let axes = s.find_all_on_battlefield(P0, &BLOODFORGED_BATTLE_AXE);
    assert_eq!(axes.len(), 2);
    let token = axes
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("a token");
    assert_eq!(s.object(token).unwrap().attached_to, None);
    assert!(s.abilities_of(token).len() >= 3);
}

/// Hammer of Nazahn: it or another Equipment entering may be attached;
/// +2/+0 and indestructible.
#[test]
fn hammer_of_nazahn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HAMMER_OF_NAZAHN, HEIRLOOM_BLADE])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut s = s;
    for card in [HAMMER_OF_NAZAHN, HEIRLOOM_BLADE] {
        s = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        }
        let asked = resolve_top(&s);
        let declined = option(&asked, P0, 0);
        let there = bf(&declined, P0, &card);
        assert_eq!(declined.object(there).unwrap().attached_to, None);
        s = option(&asked, P0, 1);
        assert_eq!(s.object(there).unwrap().attached_to, Some(bears));
    }
    assert_eq!(pt(&s, bears), (7, 3));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Heirloom Blade: a creature card sharing a creature type with the
/// creature as it was; the rest go to the bottom.
#[test]
fn heirloom_blade() {
    let s = Scenario::new()
        .battlefield(P0, &[BENALISH_HERO])
        .attached(P0, &HEIRLOOM_BLADE, P0, &BENALISH_HERO)
        .hand(P0, &[TERROR])
        .mana(P0, ManaType::Black, 2)
        .library(
            P0,
            &[FOREST, GRIZZLY_BEARS, WHITE_KNIGHT, PRODIGAL_SORCERER],
        )
        .build();
    let hero = bf(&s, P0, &BENALISH_HERO);
    assert_eq!(pt(&s, hero), (4, 2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![Target::Object(hero)],
        Payment::from_pool(),
    ));
    let asked = resolve_top(&s);
    let no = option(&asked, P0, 0);
    assert!(no.player(P0).hand.is_empty());
    let s = option(&asked, P0, 1);
    // Human Soldier: White Knight is a Human Knight.
    assert!(s.find_in_hand(P0, &WHITE_KNIGHT).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Prodigal Sorcerer"
    );
}

/// A creature with no creature type shares none: the library is only
/// revealed and put back.
#[test]
fn heirloom_blade_without_a_creature_type() {
    let blank = CardDefinition::creature(OracleId::new("test-blank"), "Blank", "{0}", &[], 1, 1);
    let s = Scenario::new()
        .permanent(P0, blank)
        .attached(P0, &HEIRLOOM_BLADE, P0, &OracleId::new("test-blank"))
        .hand(P0, &[TERROR])
        .mana(P0, ManaType::Black, 2)
        .library(P0, &[GRIZZLY_BEARS, WHITE_KNIGHT])
        .build();
    let id = bf(&s, P0, &OracleId::new("test-blank"));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TERROR,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Herald's Horn as cast with this creature type chosen.
fn horn(kind: &str, library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[HERALDS_HORN])
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, library)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &HERALDS_HORN, vec![], Payment::from_pool()));
    name(&s, P0, kind)
}

/// Creature spells of the type cost {1} less, generic mana only.
#[test]
fn heralds_horn_reduces_costs() {
    let s = horn("Dragon", &[FOREST]);
    let castable = |card: &OracleId, mana: u32| {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(card))
            .mana(P0, ManaType::Red, mana)
            .add_to(&s);
        try_cast(&s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    assert!(castable(&SHIVAN_DRAGON, 5));
    assert!(!castable(&SHIVAN_DRAGON, 4));
    assert!(!castable(&FIRE_ELEMENTAL, 4));
}

/// The upkeep look: a creature card of the type may go to the hand; any
/// other card stays on top, unrevealed.
#[test]
fn heralds_horn_upkeep() {
    let at_upkeep = |top: OracleId| {
        let s = horn("Dragon", &[FOREST, top, FOREST]);
        // The first card is drawn on turn 3 after this look: put `top` on
        // top by removing the first.
        let mut s = s;
        let first = s.player(P0).library[0];
        s.players[0].library.retain(|id| *id != first);
        s.objects.remove(&first);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep
        });
        assert_eq!(s.stack.len(), 1);
        resolve_top(&s)
    };
    let asked = at_upkeep(SHIVAN_DRAGON);
    let top = asked.player(P0).library[0];
    let taken = choose(&asked, P0, vec![top]);
    assert!(taken.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    let left = choose(&asked, P0, vec![]);
    assert_eq!(left.player(P0).library[0], top);
    let other = at_upkeep(GRIZZLY_BEARS);
    let other = if other.pending.is_some() {
        choose(&other, P0, vec![])
    } else {
        other
    };
    assert!(other.player(P0).hand.is_empty());
    assert_eq!(other.player(P0).library.len(), 2);
}

/// Mirror of the Forebears: until end of turn a copy of a creature you
/// control of the chosen type, still an artifact, without its own ability.
#[test]
fn mirror_of_the_forebears() {
    let s = Scenario::new()
        .hand(P0, &[MIRROR_OF_THE_FOREBEARS])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRROR_OF_THE_FOREBEARS,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Angel");
    let mirror = bf(&s, P0, &MIRROR_OF_THE_FOREBEARS);
    let forest = bf(&s, P0, &FOREST);
    let index = ability_index(&s, mirror, "becomes a copy");
    let at = |target: ObjectId| {
        activate(
            &s,
            P0,
            mirror,
            index,
            vec![Target::Object(target)],
            Payment::tap(&[forest]),
        )
    };
    assert!(at(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    assert!(at(bf(&s, P1, &SERRA_ANGEL)).is_err());
    let s = resolve_top(&at(bf(&s, P0, &SERRA_ANGEL)).unwrap());
    let now = s.characteristics(mirror).unwrap();
    assert_eq!(now.name, "Serra Angel");
    assert!(now.has_type(CardType::Artifact) && now.has_type(CardType::Creature));
    assert_eq!(pt(&s, mirror), (4, 4));
    assert!(
        !s.abilities_of(mirror)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(
        s.characteristics(mirror).unwrap().name,
        "Mirror of the Forebears"
    );
}
