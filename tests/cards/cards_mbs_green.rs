//! Behaviour tests for the green Mirrodin Besieged (MBS) cards.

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

/// Blightwidow: reach and infect.
#[test]
fn blightwidow_has_reach_and_infect() {
    let s = Scenario::new().battlefield(P0, &[BLIGHTWIDOW]).build();
    let id = s.find_on_battlefield(P0, &BLIGHTWIDOW).unwrap();
    assert!(s.has_keyword(id, Keyword::Reach) && s.has_keyword(id, Keyword::Infect));
}

/// Creeping Corrosion: "Destroy all artifacts." Artifact creatures too, every
/// player's.
#[test]
fn creeping_corrosion_destroys_every_artifact() {
    let s = Scenario::new()
        .hand(P0, &[CREEPING_CORROSION])
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CREEPING_CORROSION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Fangren Marauder: "Whenever an artifact is put into a graveyard from the
/// battlefield, you may gain 5 life." Anyone's artifact.
#[test]
fn fangren_marauder_gains_five_life_when_an_artifact_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FANGREN_MARAUDER])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let c = cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    );
    let c = resolve_top(&resolve_top(&c));
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).life, 25);
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P0).life, 20);
}

/// Glissa's Courier: mountainwalk.
#[test]
fn glissas_courier_has_mountainwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[GLISSAS_COURIER])
        .battlefield(P1, &[MOUNTAIN, GRIZZLY_BEARS])
        .build();
    let courier = s.find_on_battlefield(P0, &GLISSAS_COURIER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let a = to_declare_attackers(&s);
    let a = attack(&a, P0, &[courier], P1);
    let a = to_declare_blockers(&a);
    assert!(try_declare_blocks(&a, P1, &[(bears, courier)]).is_err());
}

/// Green Sun's Zenith: "Search your library for a green creature card with
/// mana value X or less, put it onto the battlefield, then shuffle. Shuffle
/// Green Sun's Zenith into its owner's library."
#[test]
fn green_suns_zenith_fetches_a_green_creature() {
    let s = Scenario::new()
        .hand(P0, &[GREEN_SUNS_ZENITH])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast_x(
        &s,
        P0,
        &GREEN_SUNS_ZENITH,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&c, P0, &HILL_GIANT);
    assert!(giant.is_some());
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![giant.unwrap()]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let c = choose(&c, P0, vec![bears]);
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(c.find_in_graveyard(P0, &GREEN_SUNS_ZENITH).is_none());
    assert!(find_in_library(&c, P0, &GREEN_SUNS_ZENITH).is_some());
}

/// Melira's Keepers: "This creature can't have counters put on it."
#[test]
fn meliras_keepers_ignores_counters() {
    let s = Scenario::new()
        .hand(P1, &[SKINRENDER])
        .battlefield(P0, &[MELIRAS_KEEPERS])
        .active_player(P1)
        .mana(P1, ManaType::Black, 2)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let keepers = s.find_on_battlefield(P0, &MELIRAS_KEEPERS).unwrap();
    let c = resolve_top(&cast(&s, P1, &SKINRENDER, vec![], Payment::from_pool()));
    let c = choose_targets(&c, P1, vec![Target::Object(keepers)]);
    let c = settle(&c);
    assert_eq!(c.power(keepers), Some(4));
    assert_eq!(
        c.object(keepers)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
}

/// Mirran Mettle: "+2/+2 until end of turn. Metalcraft - +4/+4 instead if you
/// control three or more artifacts."
#[test]
fn mirran_mettle_pumps_more_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![GRIZZLY_BEARS];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .hand(P0, &[MIRRAN_METTLE])
            .battlefield(P0, &mine)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let go = |s: &GameState| {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let c = resolve_top(&cast(
            s,
            P0,
            &MIRRAN_METTLE,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        c.power(bears)
    };
    assert_eq!(go(&build(3)), Some(6));
    assert_eq!(go(&build(2)), Some(4));
}

/// Phyrexian Hydra: "Infect. If damage would be dealt to this creature,
/// prevent that damage. Put a -1/-1 counter on this creature for each 1
/// damage prevented this way."
#[test]
fn phyrexian_hydra_trades_damage_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_HYDRA])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hydra = s.find_on_battlefield(P0, &PHYREXIAN_HYDRA).unwrap();
    assert!(s.has_keyword(hydra, Keyword::Infect));
    let c = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    ));
    assert_eq!(
        c.object(hydra)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        3
    );
    assert_eq!((c.power(hydra), c.toughness(hydra)), (Some(4), Some(4)));
    assert_eq!(c.object(hydra).unwrap().damage, 0);
}

/// Pistus Strike: "Destroy target creature with flying. Its controller gets a
/// poison counter." Ruling: even if it survives.
#[test]
fn pistus_strike_poisons_the_controller_of_a_flier() {
    let s = Scenario::new()
        .hand(P0, &[PISTUS_STRIKE])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, DARKSTEEL_SENTINEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PISTUS_STRIKE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(&cast(
        &s,
        P0,
        &PISTUS_STRIKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(c.player(P1).poison(), 1);
}

/// Plaguemaw Beast: "{T}, Sacrifice a creature: Proliferate."
#[test]
fn plaguemaw_beast_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAGUEMAW_BEAST, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .build();
    let beast = s.find_on_battlefield(P0, &PLAGUEMAW_BEAST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, beast, "Proliferate");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            beast,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let c = choose_targets(&c, P0, vec![Target::Object(angel)]);
    assert_eq!(
        c.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Praetor's Counsel: "Return all cards from your graveyard to your hand.
/// Exile Praetor's Counsel. You have no maximum hand size for the rest of the
/// game."
#[test]
fn praetors_counsel_returns_the_graveyard_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[PRAETORS_COUNSEL])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &PRAETORS_COUNSEL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).hand.len(), 2);
    assert!(c.find_in_graveyard(P0, &PRAETORS_COUNSEL).is_none());
    assert!(c.exile.iter().any(|e| {
        c.object(*e)
            .is_some_and(|o| o.card.name == "Praetor's Counsel")
    }));
    assert_eq!(c.player(P1).graveyard.len(), 1, "not theirs");
}

/// Quilled Slagwurm and Tangle Mantis: an 8/8 vanilla and a 3/4 trampler.
#[test]
fn slagwurm_and_mantis_basics() {
    let s = Scenario::new()
        .battlefield(P0, &[QUILLED_SLAGWURM, TANGLE_MANTIS])
        .build();
    let wurm = s.find_on_battlefield(P0, &QUILLED_SLAGWURM).unwrap();
    let mantis = s.find_on_battlefield(P0, &TANGLE_MANTIS).unwrap();
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(8), Some(8)));
    assert!(s.has_keyword(mantis, Keyword::Trample));
}

/// Rot Wolf: "Infect. Whenever a creature dealt damage by Rot Wolf this turn
/// dies, you may draw a card."
#[test]
fn rot_wolf_draws_when_a_creature_it_damaged_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ROT_WOLF])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let wolf = s.find_on_battlefield(P0, &ROT_WOLF).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let a = to_declare_attackers(&s);
    let a = attack(&a, P0, &[wolf], P1);
    let a = to_declare_blockers(&a);
    let a = block(&a, P1, bears, wolf);
    let a = advance_until(&a, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let a = resolve_top(&a);
    let yes = option(&a, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 1);
    assert!(yes.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let no = option(&a, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 0);
}

/// Thrun, the Last Troll: "This spell can't be countered. Hexproof.
/// {1}{G}: Regenerate Thrun."
#[test]
fn thrun_cant_be_countered_or_targeted_by_opponents() {
    let s = Scenario::new()
        .hand(P0, &[THRUN_THE_LAST_TROLL])
        .hand(P1, &[FUEL_FOR_THE_CAUSE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Blue, 2)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let c = cast(&s, P0, &THRUN_THE_LAST_TROLL, vec![], Payment::from_pool());
    let c = act(&c, GameAction::pass(P0));
    let spell = spell_at(&c, 0);
    let c = cast(
        &c,
        P1,
        &FUEL_FOR_THE_CAUSE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let c = resolve_stack(&c);
    let c = if c.pending.is_some() {
        choose_targets(&c, P1, vec![])
    } else {
        c
    };
    let c = settle(&c);
    let thrun = c.find_on_battlefield(P0, &THRUN_THE_LAST_TROLL).unwrap();
    assert!(c.has_keyword(thrun, Keyword::Hexproof));
}

/// Unnatural Predation: "Target creature gets +1/+1 and gains trample until
/// end of turn."
#[test]
fn unnatural_predation_pumps_and_grants_trample() {
    let s = Scenario::new()
        .hand(P0, &[UNNATURAL_PREDATION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &UNNATURAL_PREDATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(c.power(bears), Some(3));
    assert!(c.has_keyword(bears, Keyword::Trample));
}

/// Viridian Corrupter: "Infect. When this creature enters, destroy target
/// artifact."
#[test]
fn viridian_corrupter_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[VIRIDIAN_CORRUPTER])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &VIRIDIAN_CORRUPTER,
        vec![],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(ring)]));
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Viridian Emissary: "When this creature dies, you may search your library for
/// a basic land card, put it onto the battlefield tapped, then shuffle."
#[test]
fn viridian_emissary_ramps_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[VIRIDIAN_EMISSARY])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[SOL_RING, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let emissary = s.find_on_battlefield(P0, &VIRIDIAN_EMISSARY).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(emissary)],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    let forest = find_in_library(&yes, P0, &FOREST).unwrap();
    let yes = choose(&yes, P0, vec![forest]);
    let land = yes.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(yes.object(land).unwrap().tapped);
}

/// Phyrexian Hydra: "for each 1 damage prevented this way": none of damage
/// that can't be prevented (rule 615.12).
#[test]
fn phyrexian_hydra_gets_no_counters_for_unpreventable_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_HYDRA])
        .battlefield(P1, &[LEYLINE_OF_PUNISHMENT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hydra = bf(&s, P0, &PHYREXIAN_HYDRA);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(hydra)]);
    assert_eq!(pt(&s, hydra), (7, 7));
    assert_eq!(s.object(hydra).unwrap().damage, 3);
}
