//! Behaviour tests for the colorless Commander 2020 (C20) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn on(s: &GameState, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(P0, card).unwrap()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::PlusOnePlusOne))
}

/// Cryptic Trilobite: X counters for {X}{X}; a counter makes {C}{C}, which
/// pays for activated abilities only, two of them if you like.
#[test]
fn cryptic_trilobite_turns_counters_into_ability_mana() {
    let s = Scenario::new()
        .hand(P0, &[CRYPTIC_TRILOBITE, ORNITHOPTER, SOL_RING])
        .battlefield(P0, &[CHRONOMATON, CHRONOMATON])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let card = s.find_in_hand(P0, &CRYPTIC_TRILOBITE).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let trilobite = on(&s, &CRYPTIC_TRILOBITE);
    assert_eq!(counters(&s, trilobite), 3);
    let mana = s
        .ability_list(trilobite)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, trilobite, mana, vec![], Payment::default()).unwrap();
    assert_eq!(counters(&s, trilobite), 2);
    assert!(
        try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_err(),
        "not a spell"
    );
    let mut s = s;
    let machines: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Chronomaton")
        .map(|o| o.id)
        .collect();
    for machine in machines {
        s = activate(&s, P0, machine, 0, vec![], Payment::from_pool()).unwrap();
        s = resolve_top(&s);
        assert_eq!(counters(&s, machine), 1);
    }
}

/// Cryptic Trilobite: {1}, {T}: a +1/+1 counter.
#[test]
fn cryptic_trilobite_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTIC_TRILOBITE])
        .counters(P0, &CRYPTIC_TRILOBITE, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let trilobite = on(&s, &CRYPTIC_TRILOBITE);
    let i = ability_index(&s, trilobite, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, trilobite, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, trilobite), 2);
    assert!(s.object(trilobite).unwrap().tapped);
}

/// Bonder's Ornament: each player with one draws one card, however many
/// they control.
#[test]
fn bonders_ornament_draws_for_each_player_with_one() {
    for theirs in [false, true] {
        let mut scenario = Scenario::new()
            .battlefield(P0, &[BONDERS_ORNAMENT, BONDERS_ORNAMENT])
            .mana(P0, ManaType::Colorless, 4)
            .library(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[FOREST, FOREST, FOREST]);
        if theirs {
            scenario = scenario.battlefield(P1, &[BONDERS_ORNAMENT]);
        }
        let s = scenario.build();
        let ornament = on(&s, &BONDERS_ORNAMENT);
        let i = ability_index(&s, ornament, "draws a card");
        let s = resolve_top(&activate(&s, P0, ornament, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P1).hand.len(), usize::from(theirs));
    }
}

/// Manascape Refractor: enters tapped, has the activated abilities of every
/// land on the battlefield (the opponent's and a basic's intrinsic one too),
/// and its own costs may be paid with mana of any type as any color.
#[test]
fn manascape_refractor_has_the_lands_abilities() {
    let s = Scenario::new()
        .hand(P0, &[MANASCAPE_REFRACTOR])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MANASCAPE_REFRACTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.object(on(&s, &MANASCAPE_REFRACTOR)).unwrap().tapped);

    // Mutavault: "{1}: becomes a 2/2 creature until end of turn".
    let s = Scenario::new()
        .battlefield(P0, &[MANASCAPE_REFRACTOR, ISLAND])
        .battlefield(P1, &[MUTAVAULT, KESSIG_WOLF_RUN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let refractor = on(&s, &MANASCAPE_REFRACTOR);
    let bears = on(&s, &GRIZZLY_BEARS);
    let blue = s
        .ability_list(refractor)
        .iter()
        .filter(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .count();
    assert_eq!(blue, 3, "{{U}}, {{C}} and {{C}}");
    // Kessig Wolf Run: "{X}{R}{G}, {T}: Target creature gets +X/+0 and gains
    // trample until end of turn", with black mana.
    let i = ability_index(&s, refractor, "Target creature gets +X/+0");
    let s = act(
        &s,
        GameAction::activate(P0, refractor, i)
            .x(1)
            .targets(vec![Target::Object(bears)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.object(refractor).unwrap().tapped);
}

/// Sanctuary Blade: +2/+0 and protection from the color chosen as it was last
/// attached.
#[test]
fn sanctuary_blade_protects_from_the_last_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUARY_BLADE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let blade = on(&s, &SANCTUARY_BLADE);
    let bears = on(&s, &GRIZZLY_BEARS);
    let i = s
        .abilities_of(blade)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = activate(
        &s,
        P0,
        blade,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    let bolt = |s: &GameState| {
        try_cast(
            &act(s, GameAction::pass(P0)),
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(&s).is_err(), "protection from red");
    // Equipping the same creature: it doesn't become attached.
    let s = activate(
        &s,
        P0,
        blade,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(bolt(&s).is_err());
}

/// Twinning Staff: its own copy of a spell comes with an additional one,
/// both with new targets if you like.
#[test]
fn twinning_staff_copies_once_more() {
    let s = Scenario::new()
        .battlefield(P0, &[TWINNING_STAFF])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 8)
        .build();
    let staff = on(&s, &TWINNING_STAFF);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let i = ability_index(&s, staff, "Copy target");
    let s = activate(
        &s,
        P0,
        staff,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    let mut s = resolve_top(&s);
    for target in [P1, P0] {
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P0,
                choice: EffectChoice::NewTargets { .. }
            })
        ));
        s = choose_targets(&s, P0, vec![Target::Player(target)]);
    }
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 3);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 14));
}
