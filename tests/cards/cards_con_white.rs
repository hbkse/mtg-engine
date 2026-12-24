//! Behaviour tests for the white Conflux (CON) cards: each test casts,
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

fn tokens_of(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == player && o.card.is_token
        })
        .collect()
}

/// Aerie Mystics: "Flying. {1}{G}{U}: Creatures you control gain shroud until end
/// of turn." Only creatures on the battlefield as it resolves.
#[test]
fn aerie_mystics_gives_shroud_to_current_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AERIE_MYSTICS, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mystics = s.find_on_battlefield(P0, &AERIE_MYSTICS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(mystics, Keyword::Flying));
    let i = ability_index(&s, mystics, "gain shroud");
    let c = resolve_top(&activate(&s, P0, mystics, i, vec![], Payment::from_pool()).unwrap());
    assert!(c.has_keyword(bears, Keyword::Shroud));
    assert!(c.has_keyword(mystics, Keyword::Shroud));
    let c = act(&c, GameAction::pass(P0));
    assert!(
        try_cast(
            &c,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "shroud: can't be targeted"
    );
}

/// Asha's Favor: "Enchanted creature has flying, first strike, and vigilance."
#[test]
fn ashas_favor_grants_three_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ASHAS_FAVOR])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &ASHAS_FAVOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    for k in [Keyword::Flying, Keyword::FirstStrike, Keyword::Vigilance] {
        assert!(c.has_keyword(bears, k));
    }
}

/// Aven Trailblazer: "Domain — toughness is equal to the number of basic land types
/// among lands you control."
#[test]
fn aven_trailblazer_counts_basic_land_types() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_TRAILBLAZER, FOREST, FOREST, PLAINS])
        .battlefield(P1, &[ISLAND])
        .build();
    let t = s.find_on_battlefield(P0, &AVEN_TRAILBLAZER).unwrap();
    assert_eq!(
        (s.power(t), s.toughness(t)),
        (Some(2), Some(2)),
        "types, not lands"
    );
    assert!(s.has_keyword(t, Keyword::Flying));
    let none = Scenario::new().battlefield(P0, &[AVEN_TRAILBLAZER]).build();
    let t = none.find_on_battlefield(P0, &AVEN_TRAILBLAZER).unwrap();
    assert_eq!(none.toughness(t), Some(0));
}

/// Court Homunculus: "+1/+1 as long as you control another artifact."
#[test]
fn court_homunculus_needs_another_artifact() {
    let alone = Scenario::new().battlefield(P0, &[COURT_HOMUNCULUS]).build();
    let h = alone.find_on_battlefield(P0, &COURT_HOMUNCULUS).unwrap();
    assert_eq!((alone.power(h), alone.toughness(h)), (Some(1), Some(1)));
    let with = Scenario::new()
        .battlefield(P0, &[COURT_HOMUNCULUS, SOL_RING])
        .build();
    let h = with.find_on_battlefield(P0, &COURT_HOMUNCULUS).unwrap();
    assert_eq!((with.power(h), with.toughness(h)), (Some(2), Some(2)));
    let two = Scenario::new()
        .battlefield(P0, &[COURT_HOMUNCULUS, COURT_HOMUNCULUS])
        .build();
    for h in two.find_all_on_battlefield(P0, &COURT_HOMUNCULUS) {
        assert_eq!(
            two.power(h),
            Some(2),
            "each is another artifact for the other"
        );
    }
}

/// Darklit Gargoyle: "Flying. {B}: +2/-1 until end of turn."
#[test]
fn darklit_gargoyle_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKLIT_GARGOYLE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let g = s.find_on_battlefield(P0, &DARKLIT_GARGOYLE).unwrap();
    assert!(s.has_keyword(g, Keyword::Flying));
    let i = ability_index(&s, g, "+2/-1");
    let c = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((c.power(g), c.toughness(g)), (Some(3), Some(1)));
}

/// Gleam of Resistance: "Creatures you control get +1/+2 until end of turn. Untap
/// those creatures." and basic landcycling.
#[test]
fn gleam_of_resistance_pumps_untaps_and_landcycles() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[GLEAM_OF_RESISTANCE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &GLEAM_OF_RESISTANCE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(3), Some(4)));
    assert!(!c.object(bears).unwrap().tapped);
    assert!(c.object(giant).unwrap().tapped, "only your creatures");
    let t = Scenario::new()
        .hand(P0, &[GLEAM_OF_RESISTANCE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SOL_RING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = t.find_in_hand(P0, &GLEAM_OF_RESISTANCE).unwrap();
    let i = ability_index(&t, card, "Cycling");
    let c = resolve_top(&activate(&t, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    let c = choose(&c, P0, vec![forest]);
    assert!(c.find_in_hand(P0, &FOREST).is_some());
}

/// Lapse of Certainty: "Counter target spell. If that spell is countered this way,
/// put it on top of its owner's library instead of into that player's graveyard."
#[test]
fn lapse_of_certainty_puts_the_spell_on_top_of_its_owners_library() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .hand(P1, &[LAPSE_OF_CERTAINTY])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let c = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = c.stack[0].source_object();
    let c = act(&c, GameAction::pass(P0));
    let c = cast(
        &c,
        P1,
        &LAPSE_OF_CERTAINTY,
        vec![Target::Object(shock)],
        Payment::from_pool(),
    );
    let c = settle(&c);
    assert_eq!(c.player(P1).life, 20);
    let top = c.player(P0).library[0];
    assert_eq!(c.object(top).unwrap().card.name, "Shock");
    assert!(c.find_in_graveyard(P0, &SHOCK).is_none());
}

/// Mark of Asylum: "Prevent all noncombat damage that would be dealt to creatures
/// you control."
#[test]
fn mark_of_asylum_prevents_noncombat_damage_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MARK_OF_ASYLUM, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert_eq!(c.object(bears).unwrap().damage, 0);
    let d = settle(&resolve_top(&cast(
        &c,
        P1,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert_eq!(d.object(giant).unwrap().damage, 2, "not your creature");
    // Combat damage isn't prevented.
    let t = Scenario::new()
        .battlefield(P0, &[MARK_OF_ASYLUM, GRIZZLY_BEARS])
        .battlefield(P1, &[GOBLIN_PIKER])
        .build();
    let bears = t.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let piker = t.find_on_battlefield(P1, &GOBLIN_PIKER).unwrap();
    let a = attack(&to_declare_attackers(&t), P0, &[bears], P1);
    let b = block(&to_declare_blockers(&a), P1, piker, bears);
    let e = advance_until(&b, |s| s.turn.step == Step::EndOfCombat);
    assert!(e.find_on_battlefield(P1, &GOBLIN_PIKER).is_none());
}

/// Martial Coup: "Create X 1/1 white Soldier creature tokens. If X is 5 or more,
/// destroy all other creatures."
#[test]
fn martial_coup_wipes_only_at_five_or_more() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[MARTIAL_COUP])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Colorless, 5)
            .build()
    };
    let s = build();
    let four = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &MARTIAL_COUP,
        vec![],
        4,
        Payment::from_pool(),
    )));
    assert_eq!(tokens_of(&four, P0).len(), 4);
    assert!(
        four.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "X = 4 destroys nothing"
    );
    let five = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &MARTIAL_COUP,
        vec![],
        5,
        Payment::from_pool(),
    )));
    assert_eq!(tokens_of(&five, P0).len(), 5, "the new tokens survive");
    assert!(five.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(five.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let t = five.find_on_battlefield(P0, &MARTIAL_COUP);
    assert!(t.is_none());
}

/// Mirror-Sigil Sergeant: "At the beginning of your upkeep, if you control a blue
/// permanent, you may create a token that's a copy of this creature."
#[test]
fn mirror_sigil_sergeant_copies_itself_with_a_blue_permanent() {
    let build = |extra: &[OracleId]| {
        Scenario::new()
            .turn(3)
            .step(Step::Untap)
            .active_player(P0)
            .battlefield(P0, &[MIRROR_SIGIL_SERGEANT])
            .battlefield(P0, extra)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let up =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = build(&[AIR_ELEMENTAL]);
    let c = settle(&up(&s));
    let c = if c.pending.is_some() {
        option(&c, P0, 1)
    } else {
        c
    };
    let toks = tokens_of(&c, P0);
    assert_eq!(toks.len(), 1);
    assert_eq!((c.power(toks[0]), c.toughness(toks[0])), (Some(4), Some(4)));
    assert!(c.has_keyword(toks[0], Keyword::Trample));
    // Declined.
    let c = settle(&up(&s));
    let c = if c.pending.is_some() {
        option(&c, P0, 0)
    } else {
        c
    };
    assert!(tokens_of(&c, P0).is_empty());
    // No blue permanent: no trigger.
    let n = build(&[]);
    let n = advance_until(&n, |s| s.turn.step == Step::Draw);
    assert!(tokens_of(&n, P0).is_empty());
}

/// Nacatl Hunt-Pride: "Vigilance. {R}, {T}: Target creature can't block this turn.
/// {G}, {T}: Target creature blocks this turn if able."
#[test]
fn nacatl_hunt_pride_controls_blockers() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[NACATL_HUNT_PRIDE, GRIZZLY_BEARS, MOUNTAIN, FOREST])
            .battlefield(P1, &[HILL_GIANT])
            .build()
    };
    let s = build();
    let np = s.find_on_battlefield(P0, &NACATL_HUNT_PRIDE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.has_keyword(np, Keyword::Vigilance));
    let r = ability_index(&s, np, "can't block");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            np,
            r,
            vec![Target::Object(giant)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    let a = attack(&to_declare_attackers(&c), P0, &[bears], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::CombatDamage
    });
    if matches!(b.pending, Some(Decision::DeclareBlockers { .. })) {
        assert!(
            try_declare_blocks(&b, P1, &[(giant, bears)]).is_err(),
            "can't block"
        );
    }
    // Blocks if able: declining to block is refused.
    let g = ability_index(&s, np, "blocks this turn if able");
    let d = resolve_top(
        &activate(
            &s,
            P0,
            np,
            g,
            vec![Target::Object(giant)],
            Payment::tap(&[forest]),
        )
        .unwrap(),
    );
    let a = attack(&to_declare_attackers(&d), P0, &[bears], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        try_declare_blocks(&b, P1, &[]).is_err(),
        "must block if able"
    );
    assert!(try_declare_blocks(&b, P1, &[(giant, bears)]).is_ok());
}

/// Paragon of the Amesha: "First strike. {W}{U}{B}{R}{G}: Until end of turn, this
/// creature becomes an Angel, gets +3/+3, and gains flying and lifelink." It loses
/// Human and Knight.
#[test]
fn paragon_of_the_amesha_becomes_an_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[PARAGON_OF_THE_AMESHA])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let p = s.find_on_battlefield(P0, &PARAGON_OF_THE_AMESHA).unwrap();
    assert!(s.characteristics(p).unwrap().has_subtype("Human"));
    let i = ability_index(&s, p, "becomes an Angel");
    let c = resolve_top(&activate(&s, P0, p, i, vec![], Payment::from_pool()).unwrap());
    let ch = c.characteristics(p).unwrap();
    assert!(ch.has_subtype("Angel"));
    assert!(!ch.has_subtype("Human") && !ch.has_subtype("Knight"));
    assert_eq!((c.power(p), c.toughness(p)), (Some(5), Some(5)));
    for k in [Keyword::Flying, Keyword::Lifelink, Keyword::FirstStrike] {
        assert!(c.has_keyword(p, k));
    }
}

/// Path to Exile: "Exile target creature. Its controller may search their library
/// for a basic land card, put that card onto the battlefield tapped, then shuffle."
#[test]
fn path_to_exile_gives_its_controller_a_land() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[PATH_TO_EXILE])
            .library(P1, &[FOREST, SOL_RING, MOUNTAIN])
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &PATH_TO_EXILE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let c = if matches!(c.pending, Some(Decision::EffectChoice { .. })) {
        option(&c, P1, 1)
    } else {
        c
    };
    let sol = find_in_library(&c, P1, &SOL_RING).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![sol]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a basic land card only"
    );
    let forest = find_in_library(&c, P1, &FOREST).unwrap();
    let c = choose(&c, P1, vec![forest]);
    let land = c.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(c.object(land).unwrap().tapped);
    // Declined.
    let d = resolve_top(&cast(
        &s,
        P0,
        &PATH_TO_EXILE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let d = if matches!(d.pending, Some(Decision::EffectChoice { .. })) {
        option(&d, P1, 0)
    } else {
        d
    };
    assert!(d.find_on_battlefield(P1, &FOREST).is_none());
}

/// Rhox Meditant: "When this creature enters, if you control a green permanent, draw
/// a card."
#[test]
fn rhox_meditant_draws_with_a_green_permanent() {
    let build = |extra: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, extra)
            .hand(P0, &[RHOX_MEDITANT])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let with = settle(&resolve_top(&cast(
        &build(&[GRIZZLY_BEARS]),
        P0,
        &RHOX_MEDITANT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(with.player(P0).hand.len(), 1);
    let without = &build(&[SAVANNAH_LIONS]);
    let none = resolve_top(&cast(
        without,
        P0,
        &RHOX_MEDITANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        none.stack.is_empty(),
        "no trigger without a green permanent"
    );
    assert_eq!(none.player(P0).hand.len(), 0);
}

/// Scepter of Dominance: "{W}, {T}: Tap target permanent."
#[test]
fn scepter_of_dominance_taps_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[SCEPTER_OF_DOMINANCE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let sc = s.find_on_battlefield(P0, &SCEPTER_OF_DOMINANCE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(
        &activate(
            &s,
            P0,
            sc,
            0,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.object(giant).unwrap().tapped);
}

/// Valiant Guard is a 0/3 Human Soldier.
#[test]
fn valiant_guard_is_a_zero_three() {
    let s = Scenario::new().battlefield(P0, &[VALIANT_GUARD]).build();
    let g = s.find_on_battlefield(P0, &VALIANT_GUARD).unwrap();
    assert_eq!((s.power(g), s.toughness(g)), (Some(0), Some(3)));
}

/// Wall of Reverence: "Defender, flying. At the beginning of your end step, you may
/// gain life equal to the power of target creature you control."
#[test]
fn wall_of_reverence_gains_life_equal_to_a_creatures_power() {
    let build = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[WALL_OF_REVERENCE, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build();
    let w = s.find_on_battlefield(P0, &WALL_OF_REVERENCE).unwrap();
    assert!(s.has_keyword(w, Keyword::Defender) && s.has_keyword(w, Keyword::Flying));
    let c = advance_until(&s, |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    let c = if c.pending.is_some() {
        let giant = c.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        choose_targets(&c, P0, vec![Target::Object(giant)])
    } else {
        c
    };
    let c = settle(&c);
    let c = if c.pending.is_some() {
        option(&c, P0, 1)
    } else {
        c
    };
    assert_eq!(c.player(P0).life, 23, "Hill Giant's power");
}
