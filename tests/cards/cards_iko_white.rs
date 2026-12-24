//! Behaviour tests for the white Ikoria: Lair of Behemoths (IKO) cards.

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

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Cycles the card `card` from P0's hand (paying from the pool) and resolves everything.
fn cycle_card(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(s, id, "cycling");
    let s = activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    settle(&s)
}

/// A hand card that can be cycled for {1}, to trigger "whenever you cycle".
fn filler() -> OracleId {
    IMPOSING_VANTASAUR
}

/// Blade Banish: exiles a creature with power 4 or greater.
#[test]
fn blade_banish_needs_power_four() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[BLADE_BANISH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let big = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BLADE_BANISH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLADE_BANISH,
        vec![Target::Object(big)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_none()
    );
    assert!(
        s.find_in_graveyard(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_none(),
        "exiled"
    );
}

/// Checkpoint Officer: {1}{W},{T}: tap target creature.
#[test]
fn checkpoint_officer_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CHECKPOINT_OFFICER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let o = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, o, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            o,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(o).unwrap().tapped);
}

/// Coordinated Charge: +2/+1 for your creatures; cycling {2}.
#[test]
fn coordinated_charge_pumps_the_team_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[COORDINATED_CHARGE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COORDINATED_CHARGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(4), Some(3)));
    assert_eq!(s.power(theirs), Some(2));
    let c = Scenario::new()
        .hand(P0, &[COORDINATED_CHARGE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = cycle_card(&c, &COORDINATED_CHARGE);
    assert!(c.find_in_hand(P0, &FOREST).is_some());
}

/// Daysquad Marshal: a Human Soldier token on entering.
#[test]
fn daysquad_marshal_makes_a_soldier() {
    let s = Scenario::new()
        .hand(P0, &[DAYSQUAD_MARSHAL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DAYSQUAD_MARSHAL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Human Soldier Token"), 1);
}

/// Divine Arrow: 4 damage to an attacking or blocking creature only.
#[test]
fn divine_arrow_hits_combatants_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[DIVINE_ARROW])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears[0]], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &DIVINE_ARROW,
            vec![Target::Object(bears[1])],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINE_ARROW,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Drannith Healer: gains 1 life whenever you cycle another card (the first use of the Cycled event).
#[test]
fn drannith_healer_gains_life_for_cycling() {
    let s = Scenario::new()
        .battlefield(P0, &[DRANNITH_HEALER])
        .hand(P0, &[filler()])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_in_hand(P0, &filler()).unwrap();
    let i = ability_index(&s, id, "cycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    // The trigger goes on the stack above the cycling ability: it resolves before the draw.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert!(
        s.find_in_hand(P0, &FOREST).is_none(),
        "the draw is still on the stack"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn drannith_healer_can_cycle_itself_without_its_trigger() {
    let s = Scenario::new()
        .hand(P0, &[DRANNITH_HEALER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cycle_card(&s, &DRANNITH_HEALER);
    assert_eq!(s.player(P0).life, 20);
}

/// Drannith Magistrate: opponents can't cast spells from anywhere but their hands.
#[test]
fn drannith_magistrate_stops_casting_from_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[DRANNITH_MAGISTRATE])
        .graveyard(P1, &[CRAWL_FROM_THE_CELLAR])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Black, 4)
        .build();
    let card = s.find_in_graveyard(P1, &CRAWL_FROM_THE_CELLAR).unwrap();
    let flashback = GameAction::cast(P1, card)
        .payment(Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        })
        .build();
    assert!(apply(&s, flashback, &ApplyFlags::NONE).is_err());
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Drannith Magistrate: "their hands" are the casters' own, so an opponent
/// can't cast a card from its controller's hand either (Mindclaw Shaman).
#[test]
fn drannith_magistrate_stops_casting_from_its_controllers_hand() {
    let offered = |magistrate: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, magistrate)
            .hand(P0, &[SHOCK])
            .hand(P1, &[MINDCLAW_SHAMAN])
            .mana(P1, ManaType::Red, 5)
            .build();
        let shaman = cast(&s, P1, &MINDCLAW_SHAMAN, vec![], Payment::from_pool());
        let s = resolve_top(&choose_targets(
            &resolve_top(&shaman),
            P1,
            vec![Target::Player(P0)],
        ));
        let shock = s.find_in_hand(P0, &SHOCK).unwrap();
        cast_from(&s, P1, shock, vec![Target::Player(P0)], free()).is_ok()
    };
    assert!(offered(&[]));
    assert!(!offered(&[DRANNITH_MAGISTRATE]));
}

/// Fight as One: one or both modes.
#[test]
fn fight_as_one_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[CHECKPOINT_OFFICER, GRIZZLY_BEARS])
        .hand(P0, &[FIGHT_AS_ONE])
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand(P0, &FIGHT_AS_ONE).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let go = |modes: Vec<usize>, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(modes)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(vec![], vec![]).is_err());
    assert!(
        go(vec![0], vec![Target::Object(bears)]).is_err(),
        "not a Human"
    );
    let both = resolve_top(
        &go(
            vec![0, 1],
            vec![Target::Object(human), Target::Object(bears)],
        )
        .unwrap(),
    );
    assert_eq!(both.power(human), Some(2));
    assert_eq!(both.power(bears), Some(3));
    assert!(both.has_keyword(human, Keyword::Indestructible));
    assert!(both.has_keyword(bears, Keyword::Indestructible));
}

/// Flourishing Fox: a counter whenever you cycle another card.
#[test]
fn flourishing_fox_grows_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOURISHING_FOX])
        .hand(P0, &[filler()])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let fox = s.find_on_battlefield(P0, &FLOURISHING_FOX).unwrap();
    let s = cycle_card(&s, &filler());
    assert_eq!(s.power(fox), Some(2));
}

/// Garrison Cat: a Human Soldier when it dies.
#[test]
fn garrison_cat_leaves_a_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRISON_CAT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = s.find_on_battlefield(P0, &GARRISON_CAT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(c)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Human Soldier Token"), 1);
}

/// Imposing Vantasaur: vigilance and cycling {1}.
#[test]
fn imposing_vantasaur_has_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPOSING_VANTASAUR])
        .build();
    let v = s.find_on_battlefield(P0, &IMPOSING_VANTASAUR).unwrap();
    assert!(s.has_keyword(v, Keyword::Vigilance));
    assert_eq!((s.power(v), s.toughness(v)), (Some(3), Some(6)));
}

/// Keensight Mentor: a vigilance counter on a non-Human; {1}{W},{T}: counters on creatures with vigilance.
#[test]
fn keensight_mentor_grants_vigilance_and_rewards_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .hand(P0, &[KEENSIGHT_MENTOR])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KEENSIGHT_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(human)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    // The activated ability, with the Mentor no longer summoning sick.
    let s = Scenario::new()
        .battlefield(P0, &[KEENSIGHT_MENTOR, GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .counters(
            P0,
            &GRIZZLY_BEARS,
            CounterKind::Named("vigilance".into()),
            1,
        )
        .mana(P0, ManaType::White, 2)
        .build();
    let m = s.find_on_battlefield(P0, &KEENSIGHT_MENTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let i = ability_index(&s, m, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(human), Some(1), "no vigilance");
}

/// Light of Hope: gain 4, destroy an enchantment, or a counter.
#[test]
fn light_of_hope_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SANCTUARY_LOCKDOWN])
            .hand(P0, &[LIGHT_OF_HOPE])
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = build();
    let gain = resolve_top(&cast_mode(
        &s,
        P0,
        &LIGHT_OF_HOPE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(gain.player(P0).life, 24);
    let ench = s.find_on_battlefield(P1, &SANCTUARY_LOCKDOWN).unwrap();
    let kill = resolve_top(&cast_mode(
        &s,
        P0,
        &LIGHT_OF_HOPE,
        vec![Target::Object(ench)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(kill.find_on_battlefield(P1, &SANCTUARY_LOCKDOWN).is_none());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let counter = resolve_top(&cast_mode(
        &s,
        P0,
        &LIGHT_OF_HOPE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!(counter.power(bears), Some(3));
}

/// Luminous Broodmoth: a creature without flying that dies returns with a flying counter.
#[test]
fn luminous_broodmoth_returns_creatures_with_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMINOUS_BROODMOTH, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).expect("returned");
    assert!(s.has_keyword(back, Keyword::Flying));
    // Now it has flying: dying again doesn't bring it back.
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(back)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Maned Serval and Savai Sabertooth: keywords and bodies.
#[test]
fn vanilla_cats() {
    let s = Scenario::new()
        .battlefield(P0, &[MANED_SERVAL, SAVAI_SABERTOOTH])
        .build();
    let serval = s.find_on_battlefield(P0, &MANED_SERVAL).unwrap();
    let tooth = s.find_on_battlefield(P0, &SAVAI_SABERTOOTH).unwrap();
    assert!(s.has_keyword(serval, Keyword::Vigilance));
    assert_eq!((s.power(serval), s.toughness(serval)), (Some(1), Some(4)));
    assert_eq!((s.power(tooth), s.toughness(tooth)), (Some(3), Some(1)));
}

/// Mythos of Snapdax: each player keeps one of each type; with {B}{R} spent you choose for them.
#[test]
fn mythos_of_snapdax_leaves_one_of_each_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[MYTHOS_OF_SNAPDAX])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_SNAPDAX,
        vec![],
        Payment::from_pool(),
    ));
    // Each player chooses a creature of their own (the lands are kept regardless).
    let s = choose(&s, P0, vec![mine[0]]);
    let theirs = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![theirs])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(count(&s, P0, "Grizzly Bears"), 1);
    assert_eq!(count(&s, P1, "Grizzly Bears"), 0);
    assert_eq!(count(&s, P1, "Akoum Warrior"), 1);
    assert_eq!(count(&s, P0, "Forest"), 1, "lands aren't sacrificed");
}

#[test]
fn mythos_of_snapdax_lets_you_choose_for_them_with_black_and_red() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, AKOUM_WARRIOR_AKOUM_TEETH])
        .hand(P0, &[MYTHOS_OF_SNAPDAX])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_SNAPDAX,
        vec![],
        Payment::from_pool(),
    ));
    // P0, not P1, chooses P1's creature.
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    assert_eq!(count(&s, P1, "Grizzly Bears"), 1);
    assert_eq!(count(&s, P1, "Akoum Warrior"), 0);
}

/// Patagia Tiger: flying; +2/+2 to a Human you control on entering.
#[test]
fn patagia_tiger_pumps_a_human() {
    let s = Scenario::new()
        .battlefield(P0, &[CHECKPOINT_OFFICER, GRIZZLY_BEARS])
        .hand(P0, &[PATAGIA_TIGER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &PATAGIA_TIGER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(human)]);
    let s = settle(&s);
    assert_eq!(s.power(human), Some(3));
}

/// Perimeter Sergeant: other Humans get +1/+0 when it attacks.
#[test]
fn perimeter_sergeant_pumps_other_humans() {
    let s = Scenario::new()
        .battlefield(P0, &[PERIMETER_SERGEANT, CHECKPOINT_OFFICER, GRIZZLY_BEARS])
        .build();
    let sg = s.find_on_battlefield(P0, &PERIMETER_SERGEANT).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[sg], P1));
    assert_eq!(s.power(human), Some(2));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(sg), Some(3));
}

/// Sanctuary Lockdown: Humans get +1/+1; two Humans tap to tap an opposing creature.
#[test]
fn sanctuary_lockdown_pumps_humans_and_taps() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SANCTUARY_LOCKDOWN,
                CHECKPOINT_OFFICER,
                DAYSQUAD_MARSHAL,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let h1 = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let h2 = s.find_on_battlefield(P0, &DAYSQUAD_MARSHAL).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(h1), Some(2));
    assert_eq!(s.power(mine), Some(2));
    let l = s.find_on_battlefield(P0, &SANCTUARY_LOCKDOWN).unwrap();
    let i = ability_index(&s, l, "Tap target creature an opponent controls");
    let pay = Payment {
        additional: vec![AdditionalCost::Tap(vec![h1, h2])],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, l, i, vec![Target::Object(mine)], pay.clone()).is_err());
    let s = resolve_top(&activate(&s, P0, l, i, vec![Target::Object(theirs)], pay).unwrap());
    assert!(s.object(theirs).unwrap().tapped);
}

/// Snare Tactician: taps an opposing creature whenever you cycle a card.
#[test]
fn snare_tactician_taps_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[SNARE_TACTICIAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[filler()])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &filler()).unwrap();
    let i = ability_index(&s, id, "cycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.object(bears).unwrap().tapped);
}

/// Solid Footing: flash Aura +1/+1; with vigilance the creature deals damage equal to its toughness.
#[test]
fn solid_footing_pumps_and_uses_toughness_with_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[MANED_SERVAL, GRIZZLY_BEARS])
        .hand(P0, &[SOLID_FOOTING, SOLID_FOOTING])
        .mana(P0, ManaType::White, 2)
        .build();
    let serval = s.find_on_battlefield(P0, &MANED_SERVAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOLID_FOOTING,
        vec![Target::Object(serval)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(serval), s.toughness(serval)), (Some(2), Some(5)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOLID_FOOTING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    // The 2/5 vigilant Serval assigns 5; the Bears (no vigilance) assign 3.
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[serval], P1);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::CombatDamage && n.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 15);
}

/// Splendor Mare: lifelink; cycling puts a lifelink counter on your creature.
#[test]
fn splendor_mare_gives_a_lifelink_counter_when_cycled() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SPLENDOR_MARE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &SPLENDOR_MARE).unwrap();
    let i = ability_index(&s, id, "cycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Swallow Whole: tap a creature as a cost; exile a tapped creature; the tapper gets a counter.
#[test]
fn swallow_whole_exiles_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SWALLOW_WHOLE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let warrior = s
        .find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let go = |target: ObjectId, tap: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &SWALLOW_WHOLE).unwrap())
                .targets(vec![Target::Object(target)])
                .payment(Payment {
                    additional: vec![AdditionalCost::Tap(tap)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        go(theirs, vec![bears]).is_err(),
        "the target must be tapped"
    );
    let s = resolve_top(&go(warrior, vec![bears]).unwrap());
    assert!(
        s.find_on_battlefield(P1, &AKOUM_WARRIOR_AKOUM_TEETH)
            .is_none()
    );
    assert_eq!(s.power(bears), Some(3));
}

/// Valiant Rescuer: a Human Soldier for the first other card you cycle each turn.
#[test]
fn valiant_rescuer_triggers_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VALIANT_RESCUER])
        .hand(P0, &[filler(), COORDINATED_CHARGE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cycle_card(&s, &filler());
    assert_eq!(count(&s, P0, "Human Soldier Token"), 1);
    let s = cycle_card(&s, &COORDINATED_CHARGE);
    assert_eq!(
        count(&s, P0, "Human Soldier Token"),
        1,
        "only the first cycle each turn"
    );
}

/// Will of the All-Hunter: +2/+2, or two +1/+1 counters if it's blocking; cycling.
#[test]
fn will_of_the_all_hunter_depends_on_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WILL_OF_THE_ALL_HUNTER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pumped = resolve_top(&cast(
        &s,
        P0,
        &WILL_OF_THE_ALL_HUNTER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pumped.power(bears), Some(4));
    // Blocking: counters.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WILL_OF_THE_ALL_HUNTER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let blocker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let attacker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[attacker], P0);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, blocker, attacker);
    let s = advance_until(&s, |n| n.priority == Some(P0) && n.pending.is_none());
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILL_OF_THE_ALL_HUNTER,
        vec![Target::Object(blocker)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(blocker), Some(4), "two +1/+1 counters on a 2/2");
    assert_eq!(s.toughness(blocker), Some(4));
}

/// "This creature enters with your choice of ..." (rules 614.1c, 614.12).
#[test]
fn helica_glider_enters_with_the_chosen_counter() {
    let s = Scenario::new()
        .hand(P0, &[HELICA_GLIDER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HELICA_GLIDER, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &HELICA_GLIDER).unwrap();
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert!(!s.has_keyword(id, Keyword::Flying));
}

/// Stormwild Capridor: "If noncombat damage would be dealt to this
/// creature, prevent that damage. Put a +1/+1 counter on this creature for
/// each 1 damage prevented this way."
#[test]
fn stormwild_capridor_turns_prevented_damage_into_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMWILD_CAPRIDOR])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let goat = s.find_on_battlefield(P0, &STORMWILD_CAPRIDOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(goat)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(goat).unwrap().damage, 0);
    assert_eq!(s.power(goat), Some(4), "three +1/+1 counters");
}

/// Its ruling: damage that can't be prevented gives no counters.
#[test]
fn stormwild_capridor_gets_no_counters_for_unpreventable_damage() {
    let unpreventable =
        CardDefinition::enchantment(OracleId::new("test-unpreventable"), "Test Fury", "{0}")
            .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented()));
    let s = Scenario::new()
        .battlefield(P0, &[STORMWILD_CAPRIDOR])
        .permanent(P1, unpreventable)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let goat = s.find_on_battlefield(P0, &STORMWILD_CAPRIDOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(goat)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(goat).unwrap().damage, 2);
    assert_eq!(s.power(goat), Some(1), "no counters");
}

/// Cubwarden over a bear: the creature on top plus the abilities of both,
/// and two Cats with lifelink.
#[test]
fn cubwarden_mutates_into_two_cats() {
    let (s, id) = mutate_onto_bear(Scenario::new(), &CUBWARDEN, &GRIZZLY_BEARS, true);
    let s = settle(&s);
    assert_eq!(s.characteristics(id).unwrap().name, "Cubwarden");
    assert_eq!(pt(&s, id), (3, 5));
    assert!(s.has_keyword(id, Keyword::Lifelink));
    let cats: Vec<_> = s.permanents().filter(|o| o.card.is_token).collect();
    assert_eq!(cats.len(), 2);
    assert!(cats.iter().all(|c| {
        c.controller == P0 && pt(&s, c.id) == (1, 1) && s.has_keyword(c.id, Keyword::Lifelink)
    }));
}

/// Huntmaster Liger: the others get +X/+X, X the times it has mutated as the
/// ability resolves; not itself.
#[test]
fn huntmaster_liger_counts_its_mutations() {
    let sc = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VULPIKEET]);
    let (s, id) = mutate_onto_bear(sc, &HUNTMASTER_LIGER, &GRIZZLY_BEARS, true);
    let s = settle(&s);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(pt(&s, elves), (2, 2));
    assert_eq!(pt(&s, id), (3, 4));
    let s = settle(&mutate(&s, P0, &VULPIKEET, id, false));
    assert_eq!(pt(&s, elves), (4, 4), "+1/+1, then +2/+2");
    assert_eq!(pt(&s, id), (4, 5), "Vulpikeet's counter alone");
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (4, 4));
}

/// Majestic Auricorn under a bear: still the bear, now with vigilance.
#[test]
fn majestic_auricorn_gains_four_life() {
    let (s, id) = mutate_onto_bear(Scenario::new(), &MAJESTIC_AURICORN, &GRIZZLY_BEARS, false);
    let s = settle(&s);
    assert_eq!(s.characteristics(id).unwrap().name, "Grizzly Bears");
    assert_eq!(pt(&s, id), (2, 2));
    assert!(s.has_keyword(id, Keyword::Vigilance));
    assert_eq!(s.player(P0).life, 24);
}

/// Vulpikeet: a +1/+1 counter each time it mutates.
#[test]
fn vulpikeet_puts_a_counter_on_itself() {
    let (s, id) = mutate_onto_bear(Scenario::new(), &VULPIKEET, &GRIZZLY_BEARS, false);
    let s = settle(&s);
    assert_eq!(pt(&s, id), (3, 3));
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// "Non-Human creature you own": neither a Human nor an opponent's creature.
#[test]
fn mutate_refuses_humans_and_creatures_you_dont_own() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[VULPIKEET])
            .battlefield(P0, &[GENERAL_KUDRO_OF_DRANNITH])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let card = s.find_in_hand(P0, &VULPIKEET).unwrap();
    for onto in [
        bf(&s, P0, &GENERAL_KUDRO_OF_DRANNITH),
        bf(&s, P1, &GRIZZLY_BEARS),
    ] {
        let payment = Payment {
            alternative: Some(AlternativeCost::Mutate),
            ..Payment::from_pool()
        };
        assert!(cast_from(&s, P0, card, vec![Target::Object(onto)], payment).is_err());
    }
}
