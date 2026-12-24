//! Behaviour tests for the black Lorwyn (LRW) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Black Poplar Shaman: {2}{B}: regenerate target Treefolk.
#[test]
fn black_poplar_shaman_regenerates_a_treefolk() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLACK_POPLAR_SHAMAN, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let shaman = bf(&s, P0, &BLACK_POPLAR_SHAMAN);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, shaman, "Regenerate target Treefolk");
    // Only a Treefolk.
    assert!(
        activate(
            &s,
            P0,
            shaman,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(shaman)],
        Payment::from_pool(),
    );
    // The shaman has 3 toughness: the Bolt would destroy it.
    let s = act(&s, GameAction::pass(P1));
    let s = activate(
        &s,
        P0,
        shaman,
        i,
        vec![Target::Object(shaman)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    let shaman = bf(&s, P0, &BLACK_POPLAR_SHAMAN);
    assert!(s.object(shaman).unwrap().tapped, "regenerated");
}

/// Boggart Birth Rite: return target Goblin card from your graveyard to your
/// hand.
#[test]
fn boggart_birth_rite_returns_a_goblin_card() {
    let s = Scenario::new()
        .graveyard(P0, &[BOGGART_RAM_GANG, GRIZZLY_BEARS])
        .graveyard(P1, &[SCUZZBACK_SCRAPPER])
        .hand(P0, &[BOGGART_BIRTH_RITE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let gang = s.find_in_graveyard(P0, &BOGGART_RAM_GANG).unwrap();
    let bear = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SCUZZBACK_SCRAPPER).unwrap();
    for bad in [bear, theirs] {
        assert!(
            try_cast(
                &s,
                P0,
                &BOGGART_BIRTH_RITE,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = settle(&cast(
        &s,
        P0,
        &BOGGART_BIRTH_RITE,
        vec![Target::Object(gang)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BOGGART_RAM_GANG).is_some());
    let _ = bf;
}

fn order_all(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, P0, cards.clone()),
        _ => s.clone(),
    }
}

/// Boggart Harbinger: "When this creature enters, you may search your library
/// for a Goblin card, reveal it, then shuffle and put that card on top."
#[test]
fn boggart_harbinger_may_tutor_a_goblin_to_the_top() {
    for search in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[BOGGART_HARBINGER])
            .library(P0, &[FOREST, EXILED_BOGGART, ISLAND, SWAMP])
            .mana(P0, ManaType::Black, 3)
            .build();
        let goblin = find_in_library(&s, P0, &EXILED_BOGGART).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BOGGART_HARBINGER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(search));
        let s = if search {
            choose(&s, P0, vec![goblin])
        } else {
            s
        };
        if search {
            let top = *s.player(P0).library.first().unwrap();
            assert_eq!(s.object(top).unwrap().card.oracle_id, Some(EXILED_BOGGART));
        }
    }
}

/// Boggart Loggers: forestwalk; "{2}{B}, Sacrifice this creature: Destroy
/// target Treefolk or Forest."
#[test]
fn boggart_loggers_has_forestwalk() {
    for (land, blocked) in [(FOREST, false), (PLAINS, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BOGGART_LOGGERS])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .build();
        let l = s.find_on_battlefield(P0, &BOGGART_LOGGERS).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P0, &[l], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        assert_eq!(try_declare_blocks(&s, P1, &[(bears, l)]).is_ok(), blocked);
    }
}

#[test]
fn boggart_loggers_destroys_a_treefolk_or_forest() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BOGGART_LOGGERS])
            .battlefield(P1, &[FOREST, PLAINS, OLD_GHASTBARK])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    for victim in [FOREST, OLD_GHASTBARK] {
        let s = build();
        let l = s.find_on_battlefield(P0, &BOGGART_LOGGERS).unwrap();
        let t = s.find_on_battlefield(P1, &victim).unwrap();
        let i = ability_index(&s, l, "Destroy target Treefolk or Forest");
        let s = resolve_top(
            &activate(&s, P0, l, i, vec![Target::Object(t)], Payment::from_pool()).unwrap(),
        );
        assert!(s.find_in_graveyard(P1, &victim).is_some());
        assert!(
            s.find_in_graveyard(P0, &BOGGART_LOGGERS).is_some(),
            "sacrificed"
        );
    }
    let s = build();
    let l = s.find_on_battlefield(P0, &BOGGART_LOGGERS).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let i = ability_index(&s, l, "Destroy target Treefolk or Forest");
    assert!(
        activate(
            &s,
            P0,
            l,
            i,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Cairn Wanderer: changeling, and the keywords of creature cards in
/// graveyards.
#[test]
fn cairn_wanderer_copies_keywords_from_graveyard_creatures() {
    let s = Scenario::new().battlefield(P0, &[CAIRN_WANDERER]).build();
    let c = s.find_on_battlefield(P0, &CAIRN_WANDERER).unwrap();
    assert!(
        s.characteristics(c).unwrap().has_subtype("Elf"),
        "changeling"
    );
    assert!(!s.has_keyword(c, Keyword::Flying));

    let s = Scenario::new()
        .battlefield(P0, &[CAIRN_WANDERER])
        .graveyard(P1, &[SERRA_ANGEL, BOGGART_LOGGERS, SHOCK])
        .build();
    let c = s.find_on_battlefield(P0, &CAIRN_WANDERER).unwrap();
    assert!(s.has_keyword(c, Keyword::Flying), "any graveyard");
    assert!(s.has_keyword(c, Keyword::Vigilance));
    assert!(s.has_keyword(c, Keyword::Forestwalk), "landwalk");
    assert!(!s.has_keyword(c, Keyword::Haste));
}

#[test]
fn cairn_wanderer_gains_protection_from_graveyard_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CAIRN_WANDERER])
        .graveyard(P0, &[OVERSOUL_OF_DUSK])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let c = s.find_on_battlefield(P0, &CAIRN_WANDERER).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(c)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "protection from red"
    );
}

/// Colfenor's Plans: exile the top seven face down; play lands and cast
/// spells from them; skip your draw step; one spell each turn.
fn plans_position() -> GameState {
    Scenario::new()
        .hand(P0, &[COLFENORS_PLANS])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .library(
            P0,
            &[
                FOREST,
                SHOCK,
                GRIZZLY_BEARS,
                FOREST,
                ISLAND,
                SWAMP,
                PLAINS,
                MOUNTAIN,
                SWAMP,
                SWAMP,
            ],
        )
        .unknown_library(P1, 8)
        .build()
}

#[test]
fn colfenors_plans_exiles_seven_and_lets_you_play_a_land_from_them() {
    let s = plans_position();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COLFENORS_PLANS,
        vec![],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    assert_eq!(exiled_owned_by(&s, P0).len(), 7);
    assert_eq!(s.player(P0).library.len(), 3);
    let forest = exiled_owned_by(&s, P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Casting the Plans was this turn's spell: no second one.
    let shock = exiled_owned_by(&s, P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(SHOCK))
        .unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain])
        )
        .is_err()
    );
}

#[test]
fn colfenors_plans_skips_the_draw_and_allows_one_spell_a_turn() {
    let s = plans_position();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P0,
        &COLFENORS_PLANS,
        vec![],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    let hand_before = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(
        s.player(P0).hand.len(),
        hand_before,
        "the draw step was skipped"
    );
    let shock = exiled_owned_by(&s, P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(SHOCK))
        .unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    let bears = exiled_owned_by(&s, P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
        .unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    assert!(
        cast_from(&s, P0, bears, vec![], Payment::tap(&swamps)).is_err(),
        "a second spell this turn"
    );
}

/// Dread: "Fear. Whenever a creature deals damage to you, destroy it. When
/// Dread is put into a graveyard from anywhere, shuffle it into its owner's
/// library."
#[test]
fn dread_destroys_creatures_that_damage_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield_tapped(P0, &[DREAD])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let dread = s.find_on_battlefield(P0, &DREAD).unwrap();
    assert!(s.has_keyword(dread, Keyword::Fear));
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn dread_shuffles_itself_into_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD])
        .hand(P1, &[HEROS_DOWNFALL])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .library(P0, &[FOREST, ISLAND])
        .active_player(P1)
        .build();
    let dread = s.find_on_battlefield(P0, &DREAD).unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P1,
        &HEROS_DOWNFALL,
        vec![Target::Object(dread)],
        Payment::tap(&swamps),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(find_in_library(&s, P0, &DREAD).is_some());
    assert!(s.find_in_graveyard(P0, &DREAD).is_none());
}

/// Dreamspoiler Witches: "Whenever you cast a spell during an opponent's turn,
/// you may have target creature get -1/-1 until end of turn."
#[test]
fn dreamspoiler_witches_shrinks_a_creature_on_an_opponents_turn() {
    for yes in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[DREAMSPOILER_WITCHES, MOUNTAIN])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SHOCK])
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        );
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(s.power(bears), Some(if yes { 1 } else { 2 }));
    }
}

#[test]
fn dreamspoiler_witches_ignores_your_own_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAMSPOILER_WITCHES, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Exiled Boggart: "When this creature dies, discard a card."
#[test]
fn exiled_boggart_makes_you_discard_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[EXILED_BOGGART, MOUNTAIN])
        .hand(P0, &[SHOCK, FOREST])
        .build();
    let b = s.find_on_battlefield(P0, &EXILED_BOGGART).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(b)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &EXILED_BOGGART).is_some());
    assert!(
        s.find_in_graveyard(P0, &FOREST).is_some(),
        "discarded the only card"
    );
}

/// Eyeblight's Ending: "Destroy target non-Elf creature."
#[test]
fn eyeblights_ending_destroys_a_non_elf_creature() {
    let s = Scenario::new()
        .hand(P0, &[EYEBLIGHTS_ENDING])
        .battlefield(P1, &[GRIZZLY_BEARS, MOONGLOVE_WINNOWER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elf = s.find_on_battlefield(P1, &MOONGLOVE_WINNOWER).unwrap();
    let card = s.find_in_hand(P0, &EYEBLIGHTS_ENDING).unwrap();
    assert!(
        s.characteristics(card)
            .unwrap()
            .types
            .contains(&CardType::Kindred)
    );
    assert!(
        try_cast(
            &s,
            P0,
            &EYEBLIGHTS_ENDING,
            vec![Target::Object(elf)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYEBLIGHTS_ENDING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Facevaulter: "{B}, Sacrifice a Goblin: This creature gets +2/+2 until end
/// of turn."
#[test]
fn facevaulter_sacrifices_a_goblin_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[FACEVAULTER, EXILED_BOGGART, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let f = s.find_on_battlefield(P0, &FACEVAULTER).unwrap();
    let boggart = s.find_on_battlefield(P0, &EXILED_BOGGART).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, f, "Sacrifice a Goblin");
    let pay = |g: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(g)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, f, i, vec![], pay(bears)).is_err(),
        "not a Goblin"
    );
    let s = settle(&activate(&s, P0, f, i, vec![], pay(boggart)).unwrap());
    assert_eq!((s.power(f), s.toughness(f)), (Some(3), Some(3)));
}

/// Faerie Tauntings: "Whenever you cast a spell during an opponent's turn, you
/// may have each opponent lose 1 life."
#[test]
fn faerie_tauntings_drains_on_an_opponents_turn() {
    for yes in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[FAERIE_TAUNTINGS, MOUNTAIN])
            .hand(P0, &[SHOCK])
            .build();
        let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain]),
        );
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(s.player(P1).life, if yes { 19 } else { 20 });
    }
}

#[test]
fn faerie_tauntings_ignores_your_own_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FAERIE_TAUNTINGS, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Final Revels: choose one: all creatures +2/+0, or -0/-2.
#[test]
fn final_revels_pumps_or_shrinks_every_creature() {
    for (mode, power, toughness) in [(0, 4, 2), (1, 2, 0)] {
        let s = Scenario::new()
            .hand(P0, &[FINAL_REVELS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 5)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &FINAL_REVELS,
            vec![],
            Payment::from_pool(),
            Some(mode),
        ));
        if mode == 0 {
            assert_eq!(s.power(bears), Some(power));
            assert_eq!(s.power(giant), Some(5));
        } else {
            assert_eq!(s.toughness(giant), Some(1));
            assert!(
                s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
                "2/2 with -0/-2"
            );
        }
        let _ = toughness;
    }
}

/// Fodder Launch: "As an additional cost, sacrifice a Goblin. Target creature
/// gets -5/-5 until end of turn. Fodder Launch deals 5 damage to that
/// creature's controller."
#[test]
fn fodder_launch_sacrifices_a_goblin_and_hurts_the_controller() {
    let s = Scenario::new()
        .hand(P0, &[FODDER_LAUNCH])
        .battlefield(P0, &[EXILED_BOGGART])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let boggart = s.find_on_battlefield(P0, &EXILED_BOGGART).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FODDER_LAUNCH,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "a Goblin must be sacrificed"
    );
    let s = settle(
        &try_cast(
            &s,
            P0,
            &FODDER_LAUNCH,
            vec![Target::Object(giant)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(boggart)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 15);
}

/// Footbottom Feast: "Put any number of target creature cards from your
/// graveyard on top of your library. Draw a card."
#[test]
fn footbottom_feast_stacks_creatures_on_the_library_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[FOOTBOTTOM_FEAST])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOOTBOTTOM_FEAST,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = order_all(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        hand_before,
        "cast one, drew one of them"
    );
    assert_eq!(s.player(P0).library.len(), 3, "two on top, one drawn");
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

#[test]
fn footbottom_feast_with_no_targets_just_draws() {
    let s = Scenario::new()
        .hand(P0, &[FOOTBOTTOM_FEAST])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOOTBOTTOM_FEAST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand_before);
}

/// Ghostly Changeling: changeling and "{1}{B}: +1/+1 until end of turn".
#[test]
fn ghostly_changeling_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOSTLY_CHANGELING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let g = s.find_on_battlefield(P0, &GHOSTLY_CHANGELING).unwrap();
    assert!(s.characteristics(g).unwrap().has_subtype("Goblin"));
    let i = ability_index(&s, g, "+1/+1");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(3)));
}

/// Hornet Harasser: "When this creature dies, target creature gets -2/-2 until
/// end of turn." Mandatory.
#[test]
fn hornet_harasser_shrinks_a_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[HORNET_HARASSER, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .build();
    let h = s.find_on_battlefield(P0, &HORNET_HARASSER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(h)],
        Payment::tap(&[mountain]),
    ));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
}

/// Hunter of Eyeblights: "When this creature enters, put a +1/+1 counter on
/// target creature you don't control. {2}{B}, {T}: Destroy target creature
/// with a counter on it."
#[test]
fn hunter_of_eyeblights_marks_and_destroys() {
    let s = Scenario::new()
        .hand(P0, &[HUNTER_OF_EYEBLIGHTS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNTER_OF_EYEBLIGHTS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "you don't control"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(giant), Some(4));
}

#[test]
fn hunter_of_eyeblights_destroys_a_creature_with_any_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[HUNTER_OF_EYEBLIGHTS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let hunter = s.find_on_battlefield(P0, &HUNTER_OF_EYEBLIGHTS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, hunter, "Destroy target creature");
    assert!(
        activate(
            &s,
            P0,
            hunter,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hunter,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Knucklebone Witch: "Whenever a Goblin you control is put into a graveyard
/// from the battlefield, you may put a +1/+1 counter on this creature."
#[test]
fn knucklebone_witch_grows_when_your_goblins_die() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[KNUCKLEBONE_WITCH, EXILED_BOGGART, MOUNTAIN])
            .hand(P0, &[SHOCK, SHOCK])
            .unknown_library(P0, 3)
            .build();
        let witch = s.find_on_battlefield(P0, &KNUCKLEBONE_WITCH).unwrap();
        let boggart = s.find_on_battlefield(P0, &EXILED_BOGGART).unwrap();
        let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(boggart)],
            Payment::tap(&[mountain]),
        ));
        // The Boggart's own trigger (discard) and the Witch's.
        let mut s = s;
        let mut guard = 0;
        while (!s.stack.is_empty() || s.pending.is_some()) && guard < 8 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Optional { .. },
                    ..
                }) => option(&s, P0, usize::from(yes)),
                Some(Decision::EffectChoice { .. }) => {
                    let cards: Vec<ObjectId> = s.player(P0).hand.to_vec();
                    choose(&s, P0, vec![cards[0]])
                }
                _ => resolve_top(&s),
            };
            guard += 1;
        }
        assert_eq!(
            s.object(witch)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            u32::from(yes)
        );
    }
}

/// Lys Alana Scarblade: "{T}, Discard an Elf card: Target creature gets -X/-X
/// until end of turn, where X is the number of Elves you control."
#[test]
fn lys_alana_scarblade_shrinks_by_the_number_of_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[LYS_ALANA_SCARBLADE, MOONGLOVE_WINNOWER])
        .hand(P0, &[MOONGLOVE_WINNOWER, SHOCK])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let blade = s.find_on_battlefield(P0, &LYS_ALANA_SCARBLADE).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let elf_card = s.find_in_hand(P0, &MOONGLOVE_WINNOWER).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, blade, "Discard an Elf card");
    assert!(
        activate(
            &s,
            P0,
            blade,
            i,
            vec![Target::Object(air)],
            Payment {
                additional: vec![AdditionalCost::Discard(shock)],
                ..Payment::default()
            },
        )
        .is_err(),
        "not an Elf card"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            blade,
            i,
            vec![Target::Object(air)],
            Payment {
                additional: vec![AdditionalCost::Discard(elf_card)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    // Two Elves: the Scarblade and the Winnower.
    assert_eq!((s.power(air), s.toughness(air)), (Some(2), Some(2)));
}

/// Mad Auntie: "Other Goblin creatures you control get +1/+1. {T}: Regenerate
/// another target Goblin."
#[test]
fn mad_auntie_pumps_goblins_and_regenerates_another() {
    let s = Scenario::new()
        .battlefield(P0, &[MAD_AUNTIE, EXILED_BOGGART, GRIZZLY_BEARS])
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let auntie = s.find_on_battlefield(P0, &MAD_AUNTIE).unwrap();
    let boggart = s.find_on_battlefield(P0, &EXILED_BOGGART).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(auntie), Some(2), "not itself");
    assert_eq!(s.power(boggart), Some(3));
    assert_eq!(s.power(bears), Some(2));
    let i = ability_index(&s, auntie, "Regenerate another target Goblin");
    assert!(
        activate(
            &s,
            P0,
            auntie,
            i,
            vec![Target::Object(auntie)],
            Payment::default()
        )
        .is_err()
    );
    assert!(
        activate(
            &s,
            P0,
            auntie,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "not a Goblin"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            auntie,
            i,
            vec![Target::Object(boggart)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(boggart)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &EXILED_BOGGART).is_some(),
        "regenerated"
    );
}

/// Makeshift Mannequin: "Return target creature card from your graveyard to
/// the battlefield with a mannequin counter on it. For as long as that creature
/// has a mannequin counter on it, it has 'When this creature becomes the target
/// of a spell or ability, sacrifice it.'"
#[test]
fn makeshift_mannequin_returns_a_creature_that_dies_to_targeting() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[MAKESHIFT_MANNEQUIN])
        .graveyard(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAKESHIFT_MANNEQUIN,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let a = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(
        s.object(a)
            .unwrap()
            .counter(&CounterKind::Named("mannequin".to_string())),
        1
    );
    // Targeting it (even with a spell that can't hurt a 4/4) sacrifices it.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(a)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Marsh Flitter: flying; two Goblin Rogue tokens; "Sacrifice a Goblin: This
/// creature has base power and toughness 3/3 until end of turn."
#[test]
fn marsh_flitter_makes_goblins_and_sacrifices_one_to_grow() {
    let s = Scenario::new()
        .hand(P0, &[MARSH_FLITTER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &MARSH_FLITTER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let goblins: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Goblin Rogue Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(goblins.len(), 2);
    let f = s.find_on_battlefield(P0, &MARSH_FLITTER).unwrap();
    assert!(s.has_keyword(f, Keyword::Flying));
    let i = ability_index(&s, f, "Sacrifice a Goblin");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(goblins[0])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(f), s.toughness(f)), (Some(3), Some(3)));
}

/// Moonglove Winnower: deathtouch.
#[test]
fn moonglove_winnower_has_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[MOONGLOVE_WINNOWER])
        .build();
    let w = s.find_on_battlefield(P0, &MOONGLOVE_WINNOWER).unwrap();
    assert!(s.has_keyword(w, Keyword::Deathtouch));
}

/// Mournwhelk: "When this creature enters, target player discards two cards.
/// Evoke {3}{B}"
#[test]
fn mournwhelk_makes_a_player_discard_two() {
    let s = Scenario::new()
        .hand(P0, &[MOURNWHELK])
        .hand(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &MOURNWHELK, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let hand: Vec<ObjectId> = s.player(P1).hand.to_vec();
    let s = choose(&s, P1, vec![hand[0], hand[1]]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &MOURNWHELK).is_some());
}

#[test]
fn mournwhelk_evoked_discards_and_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[MOURNWHELK])
        .hand(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let payment = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &MOURNWHELK, vec![], payment));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &MOURNWHELK).is_some(), "sacrificed");
    assert!(s.player(P1).hand.is_empty(), "both discarded");
}

/// Nath's Buffoon: protection from Elves.
#[test]
fn naths_buffoon_has_protection_from_elves() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NATHS_BUFFOON])
        .battlefield(P1, &[MOONGLOVE_WINNOWER, GRIZZLY_BEARS])
        .hand(P1, &[EYEBLIGHTS_ENDING])
        .build();
    let buffoon = s.find_on_battlefield(P0, &NATHS_BUFFOON).unwrap();
    let elf = s.find_on_battlefield(P1, &MOONGLOVE_WINNOWER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[buffoon], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(elf, buffoon)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, buffoon)]).is_ok());
}

/// Nectar Faerie: "Flying. {B}, {T}: Target Faerie or Elf gains lifelink until
/// end of turn."
#[test]
fn nectar_faerie_gives_lifelink_to_a_faerie_or_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[NECTAR_FAERIE, MOONGLOVE_WINNOWER, EXILED_BOGGART])
        .mana(P0, ManaType::Black, 1)
        .build();
    let nf = s.find_on_battlefield(P0, &NECTAR_FAERIE).unwrap();
    let elf = s.find_on_battlefield(P0, &MOONGLOVE_WINNOWER).unwrap();
    let goblin = s.find_on_battlefield(P0, &EXILED_BOGGART).unwrap();
    assert!(s.has_keyword(nf, Keyword::Flying));
    let i = ability_index(&s, nf, "gains lifelink");
    assert!(
        activate(
            &s,
            P0,
            nf,
            i,
            vec![Target::Object(goblin)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            nf,
            i,
            vec![Target::Object(elf)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(elf, Keyword::Lifelink));
}

/// Answers a pending trigger-target choice, when there is one.
fn answer_targets(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

/// Nettlevine Blight: the enchanted permanent sacrifices itself at its
/// controller's end step and the Aura moves to a creature or land that
/// player controls.
#[test]
fn nettlevine_blight_moves_to_another_permanent() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::EndOfCombat)
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .attached(P0, &NETTLEVINE_BLIGHT, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = answer_targets(&s, P1, vec![]);
    let mut s = s;
    for _ in 0..6 {
        if let Some(Decision::EffectChoice { player, .. }) = &s.pending {
            let player = *player;
            s = choose(&s, player, vec![cub]);
        } else if !s.stack.is_empty() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "sacrificed"
    );
    let blight = bf(&s, P0, &NETTLEVINE_BLIGHT);
    assert_eq!(s.object(blight).unwrap().attached_to, Some(cub));
}

/// Nettlevine Blight: with no other creature or land to move to, the Aura
/// goes to the graveyard.
#[test]
fn nettlevine_blight_with_nowhere_to_go_is_put_into_the_graveyard() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::EndOfCombat)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &NETTLEVINE_BLIGHT, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = pass_until_decision(&s);
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![])
    } else {
        s
    };
    let s = act(&s, GameAction::pass(s.priority.unwrap_or(P1)));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &NETTLEVINE_BLIGHT).is_some());
}

/// Nightshade Stinger: flying; can't block.
#[test]
fn nightshade_stinger_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NIGHTSHADE_STINGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let st = bf(&s, P0, &NIGHTSHADE_STINGER);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(st, Keyword::Flying));
    let s = attack(&s, P1, &[bear], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(st, bear)]).is_err());
}

/// Oona's Prowler: discard a card: -2/-0; any player may activate it.
#[test]
fn oonas_prowler_can_be_shrunk_by_any_player() {
    let s = Scenario::new()
        .battlefield(P0, &[OONAS_PROWLER])
        .hand(P1, &[OPT])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let p = bf(&s, P0, &OONAS_PROWLER);
    let i = ability_index(&s, p, "Discard a card");
    assert_eq!(s.power(p), Some(3));
    let opt = s.find_in_hand(P1, &OPT).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = settle(
        &activate(
            &s,
            P1,
            p,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(opt)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(p), Some(1));
    assert!(s.find_in_graveyard(P1, &OPT).is_some());
}

/// Oona's Prowler: its controller can use it too.
#[test]
fn oonas_prowler_can_be_activated_by_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[OONAS_PROWLER])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let p = bf(&s, P0, &OONAS_PROWLER);
    let i = ability_index(&s, p, "Discard a card");
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            p,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bears)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(p), Some(1));
}

/// Peppersmoke: -1/-1; if you control a Faerie, draw a card (checked as it
/// resolves).
#[test]
fn peppersmoke_draws_only_with_a_faerie() {
    for (faerie, draws) in [(false, 0), (true, 1)] {
        let mine: Vec<OracleId> = if faerie {
            vec![NIGHTSHADE_STINGER]
        } else {
            vec![]
        };
        let s = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &mine)
            .hand(P0, &[PEPPERSMOKE])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Black, 1)
            .build();
        let bear = bf(&s, P1, &GRIZZLY_BEARS);
        let s = settle(&cast(
            &s,
            P0,
            &PEPPERSMOKE,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(bear), Some(1));
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

/// Profane Command: choose two; X applies to each X.
#[test]
fn profane_command_drains_and_shrinks_with_x() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PROFANE_COMMAND])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &PROFANE_COMMAND).unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1), Target::Object(giant)])
            .payment(Payment::from_pool())
            .x(3)
            .modes(vec![0, 2])
            .build(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "-3/-3");
}

/// Profane Command: return a creature card with mana value X or less.
#[test]
fn profane_command_reanimates_within_the_mana_value_limit() {
    let s = Scenario::new()
        .graveyard(P0, &[CURSECATCHER, HILL_GIANT])
        .hand(P0, &[PROFANE_COMMAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let small = s.find_in_graveyard(P0, &CURSECATCHER).unwrap();
    let big = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &PROFANE_COMMAND).unwrap();
    let cast_with = |target: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1), Target::Object(target)])
                .payment(Payment::from_pool())
                .x(2)
                .modes(vec![0, 1])
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_with(big).is_err(), "mana value 4 > 2");
    let s = settle(&cast_with(small).unwrap());
    assert!(s.find_on_battlefield(P0, &CURSECATCHER).is_some());
}

/// Profane Command: up to X creatures gain fear.
#[test]
fn profane_command_gives_fear_to_up_to_x_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB])
        .hand(P0, &[PROFANE_COMMAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let cub = bf(&s, P0, &BEAR_CUB);
    let card = s.find_in_hand(P0, &PROFANE_COMMAND).unwrap();
    let build = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .x(2)
                .modes(vec![0, 3])
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        build(vec![
            Target::Player(P1),
            Target::Object(bear),
            Target::Object(giant),
            Target::Object(cub)
        ])
        .is_err(),
        "three targets for X = 2"
    );
    let s = settle(
        &build(vec![
            Target::Player(P1),
            Target::Object(bear),
            Target::Object(giant),
        ])
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Fear) && s.has_keyword(giant, Keyword::Fear));
    assert!(!s.has_keyword(cub, Keyword::Fear));
}

/// Prowess of the Fair: whenever another nontoken Elf is put into your
/// graveyard from the battlefield, you may create a 1/1 Elf Warrior.
#[test]
fn prowess_of_the_fair_makes_an_elf_warrior() {
    for make in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[PROWESS_OF_THE_FAIR, SCARRED_VINEBREEDER])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .build();
        let elf = bf(&s, P0, &SCARRED_VINEBREEDER);
        assert!(
            s.characteristics(bf(&s, P0, &PROWESS_OF_THE_FAIR))
                .unwrap()
                .has_subtype("Elf")
        );
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(elf)],
            Payment::from_pool(),
        );
        let s = pass_until_decision(&act(&s, GameAction::pass(P1)));
        let s = option(&s, P0, usize::from(make));
        let tokens = s
            .permanents()
            .filter(|o| o.card.name == "Elf Warrior Token")
            .count();
        assert_eq!(tokens, usize::from(make));
    }
}

/// Quill-Slinger Boggart: whenever a player casts a Kithkin spell, you may
/// have target player lose 1 life.
#[test]
fn quill_slinger_boggart_drains_for_kithkin_spells() {
    for caster in [P0, P1] {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[QUILL_SLINGER_BOGGART])
            .hand(caster, &[KITHKIN_HEALER, GRIZZLY_BEARS])
            .mana(caster, ManaType::White, 3)
            .mana(caster, ManaType::Green, 2)
            .build();
        let s = cast(&s, caster, &KITHKIN_HEALER, vec![], Payment::from_pool());
        let s = answer_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, 1);
        assert_eq!(s.player(P1).life, 19, "caster {caster:?}");
    }
}

/// Scarred Vinebreeder: {2}{B}, exile an Elf card from your graveyard: +3/+3.
#[test]
fn scarred_vinebreeder_exiles_an_elf_for_a_boost() {
    let s = Scenario::new()
        .battlefield(P0, &[SCARRED_VINEBREEDER])
        .graveyard(P0, &[HEARTMENDER, GRIZZLY_BEARS, DEVOTED_DRUID])
        .mana(P0, ManaType::Black, 3)
        .build();
    let v = bf(&s, P0, &SCARRED_VINEBREEDER);
    let druid = s.find_in_graveyard(P0, &DEVOTED_DRUID).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, v, "Exile an Elf card");
    let pay = |card| Payment {
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, v, i, vec![], pay(bears)).is_err(),
        "not an Elf"
    );
    let s = settle(&activate(&s, P0, v, i, vec![], pay(druid)).unwrap());
    assert_eq!((s.power(v), s.toughness(v)), (Some(4), Some(4)));
    assert!(s.find_in_graveyard(P0, &DEVOTED_DRUID).is_none());
}

/// Shriekmaw: fear; when it enters, destroy target nonartifact, nonblack
/// creature.
#[test]
fn shriekmaw_destroys_a_nonartifact_nonblack_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, ASHENMOOR_COHORT, ORNITHOPTER])
        .hand(P0, &[SHRIEKMAW])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let cohort = bf(&s, P1, &ASHENMOOR_COHORT);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast(&s, P0, &SHRIEKMAW, vec![], Payment::from_pool()));
    for bad in [cohort, thopter] {
        let r = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bad)],
            },
            &ApplyFlags::NONE,
        );
        assert!(r.is_err());
    }
    let s = answer_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.has_keyword(bf(&s, P0, &SHRIEKMAW), Keyword::Fear));
}

/// Shriekmaw: evoke {1}{B}: its trigger still destroys, then it's sacrificed.
#[test]
fn shriekmaw_evoked_destroys_and_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHRIEKMAW])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &SHRIEKMAW,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Evoke),
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let s = answer_targets(&s, P0, vec![Target::Object(bears)]);
    let s = pass_until_decision(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SHRIEKMAW).is_some());
}

/// Skeletal Changeling: {1}{B}: regenerate it.
#[test]
fn skeletal_changeling_regenerates() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SKELETAL_CHANGELING])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let c = bf(&s, P0, &SKELETAL_CHANGELING);
    assert!(s.characteristics(c).unwrap().has_subtype("Elf"));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(c)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, c, "Regenerate");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(bf(&s, P0, &SKELETAL_CHANGELING)).unwrap().tapped);
}

/// Spiderwig Boggart: when it enters, target creature gains fear until end
/// of turn.
#[test]
fn spiderwig_boggart_gives_fear() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SPIDERWIG_BOGGART])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIDERWIG_BOGGART,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = settle(&s);
    assert!(s.has_keyword(bear, Keyword::Fear));
}

/// Squeaking Pie Sneak: reveal a Goblin card from hand or pay {3}; fear.
#[test]
fn squeaking_pie_sneak_needs_a_reveal_or_three_more() {
    let s = Scenario::new()
        .hand(P0, &[SQUEAKING_PIE_SNEAK, BOGGART_RAM_GANG, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let gang = s.find_in_hand(P0, &BOGGART_RAM_GANG).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let with = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &SQUEAKING_PIE_SNEAK,
            vec![],
            with(vec![AdditionalCost::OneOf(1)])
        )
        .is_err(),
        "can't pay {{3}}"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &SQUEAKING_PIE_SNEAK,
            vec![],
            with(vec![
                AdditionalCost::OneOf(0),
                AdditionalCost::Reveal(bears)
            ])
        )
        .is_err(),
        "not a Goblin"
    );
    let s = settle(&cast(
        &s,
        P0,
        &SQUEAKING_PIE_SNEAK,
        vec![],
        with(vec![AdditionalCost::OneOf(0), AdditionalCost::Reveal(gang)]),
    ));
    assert!(s.has_keyword(bf(&s, P0, &SQUEAKING_PIE_SNEAK), Keyword::Fear));
}

/// Thieving Sprite: target player reveals X cards (X the number of Faeries
/// you control); you choose one; that player discards it.
#[test]
fn thieving_sprite_discards_one_of_the_revealed_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTSHADE_STINGER])
        .hand(P0, &[THIEVING_SPRITE])
        .hand(P1, &[GRIZZLY_BEARS, OPT, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THIEVING_SPRITE,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // X is 2: P1 reveals two of their three cards.
    let revealed: Vec<ObjectId> = s.player(P1).hand[..2].to_vec();
    let s = choose(&s, P1, revealed.clone());
    // P0 chooses one of the revealed cards.
    let s = choose(&s, P0, vec![revealed[0]]);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Thorntooth Witch: whenever you cast a Treefolk spell, you may have target
/// creature get +3/-3 until end of turn.
#[test]
fn thorntooth_witch_gives_plus_three_minus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNTOOTH_WITCH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BLACK_POPLAR_SHAMAN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &BLACK_POPLAR_SHAMAN, vec![], Payment::from_pool());
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "2/2 gets -3 toughness"
    );
}

/// Thorntooth Witch: non-Treefolk spells don't trigger it.
#[test]
fn thorntooth_witch_ignores_other_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THORNTOOTH_WITCH])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Warren Pilferers: return target creature card from your graveyard to your
/// hand; if it's a Goblin card, gain haste until end of turn.
#[test]
fn warren_pilferers_returns_a_creature_and_maybe_gains_haste() {
    for (card, haste) in [(BOGGART_RAM_GANG, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .graveyard(P0, std::slice::from_ref(&card))
            .hand(P0, &[WARREN_PILFERERS])
            .mana(P0, ManaType::Black, 5)
            .build();
        let target = s.find_in_graveyard(P0, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &WARREN_PILFERERS,
            vec![],
            Payment::from_pool(),
        ));
        let s = answer_targets(&s, P0, vec![Target::Object(target)]);
        let s = settle(&s);
        assert!(s.find_in_hand(P0, &card).is_some());
        assert_eq!(
            s.has_keyword(bf(&s, P0, &WARREN_PILFERERS), Keyword::Haste),
            haste
        );
    }
}

/// Hoarder's Greed: "You lose 2 life and draw two cards, then clash with
/// an opponent. If you win, repeat this process." Ruling: it repeats until
/// its controller doesn't win the clash.
#[test]
fn hoarders_greed_repeats_while_the_clash_is_won() {
    let s = Scenario::new()
        .hand(P0, &[HOARDERS_GREED])
        .library(P0, &[FOREST, FOREST, SERRA_ANGEL, FOREST, FOREST])
        .library(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &HOARDERS_GREED, vec![], Payment::from_pool()));
    // First pass: two Forests drawn; Serra Angel (5) beats Grizzly Bears (2).
    assert_eq!(s.player(P0).life, 18);
    let s = option(&option(&s, P0, 0), P1, 0);
    // Second pass: Serra Angel and a Forest drawn; a Forest (0) loses.
    let s = option(&option(&s, P0, 0), P1, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 16);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Hoarder's Greed: a lost first clash ends it after one pass.
#[test]
fn hoarders_greed_stops_on_a_lost_clash() {
    let s = Scenario::new()
        .hand(P0, &[HOARDERS_GREED])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &HOARDERS_GREED, vec![], Payment::from_pool()));
    let s = option(&option(&s, P0, 0), P1, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Bog Hoodlums: can't block; a won clash as it enters gives it a +1/+1
/// counter.
#[test]
fn bog_hoodlums_grows_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[BOG_HOODLUMS])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &BOG_HOODLUMS, vec![], Payment::from_pool()));
    let s = keep_tops(&resolve_top(&s));
    let hoodlums = bf(&s, P0, &BOG_HOODLUMS);
    assert_eq!(s.power(hoodlums), Some(5));
    let abilities = s.characteristics(hoodlums).unwrap().abilities;
    assert!(abilities.iter().any(|a| matches!(
        a,
        Ability::Static(StaticAbility::Restriction {
            restriction: Restriction::CantBlock,
            ..
        })
    )));
}

/// Boggart Mob: champions a Goblin; each Goblin you control that deals
/// combat damage to a player may make a Goblin Rogue.
#[test]
fn boggart_mob_makes_rogues_when_goblins_connect() {
    let s = Scenario::new()
        .hand(P0, &[BOGGART_MOB])
        .battlefield(P0, &[MUDBUTTON_TORCHRUNNER])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .library(P1, &[SWAMP, SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let torch = bf(&s, P0, &MUDBUTTON_TORCHRUNNER);
    let s = resolve_top(&cast(&s, P0, &BOGGART_MOB, vec![], Payment::from_pool()));
    let s = choose(&resolve_top(&s), P0, vec![torch]);
    assert!(s.find_on_battlefield(P0, &MUDBUTTON_TORCHRUNNER).is_none());
    // A later turn: the Mob (a Goblin itself) attacks.
    let mob = bf(&s, P0, &BOGGART_MOB);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.priority.is_some());
    let s = hit_unblocked(&s, mob);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    let rogues = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Goblin Rogue Token")
        .count();
    assert_eq!(rogues, 1);
}

/// Weed Strangle: destroys the creature; a won clash gains life equal to
/// its toughness as it last existed.
#[test]
fn weed_strangle_gains_life_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[WEED_STRANGLE])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &WEED_STRANGLE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 24);
}
