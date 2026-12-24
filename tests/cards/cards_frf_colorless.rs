//! Behaviour tests for the colorless Fate Reforged (FRF) cards.

#![allow(dead_code)]

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

// ---- colorless ----

/// Goblin Boom Keg: sacrificed at your upkeep, and whenever it goes to the
/// graveyard from the battlefield (any way) it deals 3 damage to any target.
#[test]
fn goblin_boom_keg_explodes_when_sacrificed_or_destroyed() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BOOM_KEG])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert!(!on_bf(&s, P0, &GOBLIN_BOOM_KEG));
    assert_eq!(life(&s, P1), 17);
    // Destroyed instead.
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_BOOM_KEG])
        .hand(P1, &[SHATTER])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let keg = bf(&s, P0, &GOBLIN_BOOM_KEG);
    let s = cast(&s, P1, &SHATTER, vec![obj(keg)], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
}

/// Hero's Blade: +3/+2; when a legendary creature you control enters, you may
/// attach it (not for a nonlegendary one).
#[test]
fn heros_blade_attaches_to_entering_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HEROS_BLADE])
        .hand(P0, &[ANAFENZA_THE_FOREMOST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let blade = bf(&s, P0, &HEROS_BLADE);
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        s.pending.is_none(),
        "no trigger for a nonlegendary creature"
    );
    let s = cast(&s, P0, &ANAFENZA_THE_FOREMOST, vec![], Payment::from_pool());
    let s = settle(&s);
    let s = if s.pending.is_some() {
        settle(&option(&s, P0, 1))
    } else {
        s
    };
    let anafenza = bf(&s, P0, &ANAFENZA_THE_FOREMOST);
    assert_eq!(s.object(blade).unwrap().attached_to, Some(anafenza));
    assert_eq!(s.power(anafenza), Some(4 + 3));
}

/// Hewed Stone Retainers: castable only after another spell this turn (even
/// one still on the stack, ruling).
#[test]
fn hewed_stone_retainers_needs_another_spell_first() {
    let s = Scenario::new()
        .hand(P0, &[HEWED_STONE_RETAINERS, SHOCK])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(&s, P0, &HEWED_STONE_RETAINERS, vec![], Payment::from_pool()).is_err(),
        "no other spell yet"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Shock resolved; it was still another spell cast this turn.
    let s = settle(&cast(
        &s,
        P0,
        &HEWED_STONE_RETAINERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P0, &HEWED_STONE_RETAINERS));
}

/// Pilgrim of the Fires: a 6/4 with first strike and trample.
#[test]
fn pilgrim_of_the_fires_has_first_strike_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[PILGRIM_OF_THE_FIRES])
        .build();
    let p = bf(&s, P0, &PILGRIM_OF_THE_FIRES);
    assert!(s.has_keyword(p, Keyword::FirstStrike) && s.has_keyword(p, Keyword::Trample));
    assert_eq!((s.power(p), s.toughness(p)), (Some(6), Some(4)));
}

/// Scroll of the Masters: a lore counter for each noncreature spell; the
/// pump is +1/+1 for each lore counter as it resolves.
#[test]
fn scroll_of_the_masters_counts_lore_counters() {
    let lore = || CounterKind::Named("lore".into());
    let s = Scenario::new()
        .battlefield(P0, &[SCROLL_OF_THE_MASTERS, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let scroll = bf(&s, P0, &SCROLL_OF_THE_MASTERS);
    let _bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(
        s.object(scroll).unwrap().counter(&lore()),
        0,
        "a creature spell"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(scroll).unwrap().counter(&lore()), 1);
    let s = Scenario::new()
        .battlefield(P0, &[SCROLL_OF_THE_MASTERS, GRIZZLY_BEARS])
        .counters(P0, &SCROLL_OF_THE_MASTERS, lore(), 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let scroll = bf(&s, P0, &SCROLL_OF_THE_MASTERS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, scroll, "for each lore counter");
    let s =
        resolve_top(&activate(&s, P0, scroll, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Ugin's Construct: sacrifice a permanent that's one or more colors; only
/// colorless permanents means nothing is sacrificed (ruling).
#[test]
fn ugins_construct_sacrifices_a_colored_permanent() {
    let s = Scenario::new()
        .hand(P0, &[UGINS_CONSTRUCT])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &UGINS_CONSTRUCT,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        settle(&choose(&s, P0, vec![bears]))
    } else {
        s
    };
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS));
    assert!(on_bf(&s, P0, &FOREST) && on_bf(&s, P0, &UGINS_CONSTRUCT));
    // Only colorless permanents: it's not sacrificed itself.
    let s = Scenario::new()
        .hand(P0, &[UGINS_CONSTRUCT])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &UGINS_CONSTRUCT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(on_bf(&s, P0, &FOREST) && on_bf(&s, P0, &UGINS_CONSTRUCT));
}

// ----- Crucible of the Spirit Dragon -----

fn storage() -> CounterKind {
    CounterKind::Named("storage".into())
}

fn crucible_with(counters: u32, hand: &[OracleId]) -> (GameState, ObjectId) {
    let mut scenario = Scenario::new()
        .battlefield(P0, &[CRUCIBLE_OF_THE_SPIRIT_DRAGON])
        .hand(P0, hand);
    if counters > 0 {
        scenario = scenario.counters(P0, &CRUCIBLE_OF_THE_SPIRIT_DRAGON, storage(), counters);
    }
    let s = scenario.build();
    let crucible = s
        .find_on_battlefield(P0, &CRUCIBLE_OF_THE_SPIRIT_DRAGON)
        .unwrap();
    (s, crucible)
}

fn crucible_colors(crucible: ObjectId, mana: Vec<ManaType>) -> AdditionalCost {
    AdditionalCost::ManaCombination {
        source: crucible,
        ability: 2,
        mana,
    }
}

// {T}: Add {C}; {1}, {T}: a storage counter.
#[test]
fn crucible_of_the_spirit_dragon_taps_for_colorless_and_stores() {
    let (s, crucible) = crucible_with(0, &[]);
    let tapped = activate(&s, P0, crucible, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 1);
    let s = resolve_top(&activate(&s, P0, crucible, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(crucible).unwrap().counter(&storage()), 1);
}

// Remove X storage counters: X mana in any combination of colors, chosen
// with the X.
#[test]
fn crucible_of_the_spirit_dragon_adds_x_mana_in_any_combination() {
    let (s, crucible) = crucible_with(4, &[]);
    let payment = Payment {
        additional: vec![crucible_colors(
            crucible,
            vec![ManaType::Red, ManaType::Red, ManaType::Blue],
        )],
        ..Payment::default()
    };
    let s = activate_x(&s, P0, crucible, 2, vec![], payment, 3).unwrap();
    assert_eq!(s.object(crucible).unwrap().counter(&storage()), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

// Spend this mana only on Dragon spells (and abilities of Dragons): it
// casts Dragon Hatchling, not Grizzly Bears.
#[test]
fn crucible_of_the_spirit_dragon_mana_is_only_for_dragons() {
    let (s, crucible) = crucible_with(2, &[DRAGON_HATCHLING, GRIZZLY_BEARS]);
    let paying = |colors: Vec<ManaType>| {
        let mut payment = Payment::tap(&[crucible]);
        payment.mana_sources[0].ability = 2;
        payment.additional = vec![
            crucible_colors(crucible, colors),
            AdditionalCost::ManaAbilityX {
                source: crucible,
                ability: 2,
                x: 2,
            },
        ];
        payment
    };
    assert!(
        try_cast(
            &s,
            P0,
            &GRIZZLY_BEARS,
            vec![],
            paying(vec![ManaType::Green, ManaType::Green])
        )
        .is_err()
    );
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &DRAGON_HATCHLING,
            vec![],
            paying(vec![ManaType::Red, ManaType::Red]),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &DRAGON_HATCHLING).is_some());
}

// Ruling: it pays for an ability of a Dragon on the battlefield.
#[test]
fn crucible_of_the_spirit_dragon_pays_for_a_dragons_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUCIBLE_OF_THE_SPIRIT_DRAGON, DRAGON_HATCHLING])
        .counters(P0, &CRUCIBLE_OF_THE_SPIRIT_DRAGON, storage(), 1)
        .build();
    let crucible = s
        .find_on_battlefield(P0, &CRUCIBLE_OF_THE_SPIRIT_DRAGON)
        .unwrap();
    let hatchling = s.find_on_battlefield(P0, &DRAGON_HATCHLING).unwrap();
    let mut payment = Payment::tap(&[crucible]);
    payment.mana_sources[0].ability = 2;
    payment.additional = vec![
        crucible_colors(crucible, vec![ManaType::Red]),
        AdditionalCost::ManaAbilityX {
            source: crucible,
            ability: 2,
            x: 1,
        },
    ];
    let pump = ability_index(&s, hatchling, "{R}:");
    let s = resolve_top(&activate(&s, P0, hatchling, pump, vec![], payment).unwrap());
    assert_eq!(s.power(hatchling), Some(1));
}
