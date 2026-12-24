//! Behaviour tests for the white Planeshift (PLS) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn colours_activate(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    resolve_top(&activate(s, P0, source, i, targets, Payment::from_pool()).unwrap())
}

#[test]
fn heroic_defiance_stops_while_the_creature_shares_a_most_common_color() {
    let power = |more: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, more)
            .attached(P0, &HEROIC_DEFIANCE, P0, &GRIZZLY_BEARS)
            .build();
        s.power(colours_on(&s, P0, &GRIZZLY_BEARS)).unwrap()
    };
    // Green is tied with the white Aura itself.
    assert_eq!(power(&[]), 2);
    assert_eq!(power(&[WHITE_KNIGHT]), 5);
    assert_eq!(power(&[WHITE_KNIGHT, KAVU_CLIMBER]), 2);
}

#[test]
fn guard_dogs_prevents_the_combat_damage_of_a_creature_sharing_a_color() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUARD_DOGS, HILL_GIANT])
        .battlefield(P1, &[GRAY_OGRE])
        .mana(P0, ManaType::White, 3)
        .build();
    let ogre = colours_on(&s, P1, &GRAY_OGRE);
    let dogs = colours_on(&s, P0, &GUARD_DOGS);
    let giant = colours_on(&s, P0, &HILL_GIANT);
    let s = attack(&s, P1, &[ogre], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = colours_activate(&s, dogs, "Prevent", vec![Target::Object(ogre)]);
    for (chosen, life) in [(giant, 20), (dogs, 18)] {
        let s = choose(&s, P0, vec![chosen]);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P0).life, life);
    }
}

#[test]
fn samite_elder_gives_protection_from_each_of_the_permanents_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMITE_ELDER, WATCHWOLF, HILL_GIANT, SOL_RING])
        .hand(P1, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let elder = colours_on(&s, P0, &SAMITE_ELDER);
    let giant = Target::Object(colours_on(&s, P0, &HILL_GIANT));
    let can_target = |s: &GameState, color: Color| {
        // A creature's ability has that creature as its source.
        let source = match color {
            Color::Red => *s
                .player(P1)
                .hand
                .iter()
                .find(|c| s.object(**c).unwrap().card.name == "Lightning Bolt")
                .unwrap(),
            _ => colours_on(s, P1, &GRIZZLY_BEARS),
        };
        s.legal_targets(&TargetSpec::creature(), P1, Some(source))
            .contains(&giant)
    };
    let elect = |card: &OracleId| {
        let target = Target::Object(colours_on(&s, P0, card));
        colours_activate(&s, elder, "Choose target", vec![target])
    };
    let gold = elect(&WATCHWOLF);
    assert!(!can_target(&gold, Color::Green) && can_target(&gold, Color::Red));
    let red = elect(&HILL_GIANT);
    assert!(can_target(&red, Color::Green) && !can_target(&red, Color::Red));
    let colorless = elect(&SOL_RING);
    assert!(can_target(&colorless, Color::Green) && can_target(&colorless, Color::Red));
}

fn cards_10_creature(key: &str, cost: &str) -> CardDefinition {
    CardDefinition::creature(OracleId::new(key), key, cost, &["Bear"], 2, 2)
}

fn cards_10_colors(s: &GameState, id: ObjectId) -> Vec<mana::Color> {
    s.characteristics(id).unwrap().colors.clone()
}

#[test]
fn aura_blast_destroys_an_enchantment_and_draws() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[AURA_BLAST])
            .permanent(
                P1,
                CardDefinition::enchantment(OracleId::new("test-10-ench"), "Ward", "{W}"),
            )
            .permanent(P1, cards_10_creature("test-10-bear", "{G}"))
            .unknown_library(P0, 2),
        P0,
        "{1}{W}",
    )
    .build();
    let ward = s.find_on_battlefield_named(P1, "Ward").unwrap();
    let bear = s.find_on_battlefield_named(P1, "test-10-bear").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AURA_BLAST,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_stack(&cast(
        &s,
        P0,
        &AURA_BLAST,
        vec![Target::Object(ward)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P1, "Ward").is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn aurora_griffin_makes_a_permanent_white_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[AURORA_GRIFFIN])
        .permanent(P1, cards_10_creature("test-10-bear", "{G}"))
        .mana(P0, ManaType::White, 1)
        .build();
    let griffin = s.find_on_battlefield(P0, &AURORA_GRIFFIN).unwrap();
    let bear = s.find_on_battlefield_named(P1, "test-10-bear").unwrap();
    assert!(s.has_keyword(griffin, Keyword::Flying));
    let i = ability_index(&s, griffin, "becomes white");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            griffin,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(cards_10_colors(&s, bear), vec![mana::Color::White]);
}

#[test]
fn disciple_of_kangee_grants_flying_and_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[DISCIPLE_OF_KANGEE])
        .permanent(P0, cards_10_creature("test-10-bear", "{G}"))
        .mana(P0, ManaType::Blue, 1)
        .build();
    let disciple = s.find_on_battlefield(P0, &DISCIPLE_OF_KANGEE).unwrap();
    let bear = s.find_on_battlefield_named(P0, "test-10-bear").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            disciple,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert_eq!(cards_10_colors(&s, bear), vec![mana::Color::Blue]);
    assert!(s.object(disciple).unwrap().tapped);
}

#[test]
fn dominarias_judgment_protects_by_the_lands_you_control() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[DOMINARIAS_JUDGMENT, DOOM_BLADE, LIGHTNING_BOLT])
            .battlefield(P0, &[SWAMP, PLAINS])
            .permanent(P0, cards_10_creature("test-10-bear", "{G}")),
        P0,
        "{2}{W}{B}{B}{R}",
    )
    .build();
    let bear = s.find_on_battlefield_named(P0, "test-10-bear").unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DOMINARIAS_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    // Protection from black (Swamp): Doom Blade can't target it.
    let target = vec![Target::Object(bear)];
    assert!(try_cast(&s, P0, &DOOM_BLADE, target.clone(), Payment::from_pool()).is_err());
    // Not from red: no Mountain.
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, target, Payment::from_pool()).is_ok());
}

#[test]
fn hobble_stops_attacks_and_blocks_only_by_black_creatures() {
    for (cost, blocks) in [("{B}", false), ("{G}", true)] {
        let s = pool_for(
            Scenario::new()
                .hand(P0, &[HOBBLE])
                .permanent(P0, cards_10_creature("test-10-attacker", "{G}"))
                .permanent(P1, cards_10_creature("test-10-held", cost))
                .unknown_library(P0, 2),
            P0,
            "{2}{W}",
        )
        .build();
        let held = s.find_on_battlefield_named(P1, "test-10-held").unwrap();
        let attacker = s.find_on_battlefield_named(P0, "test-10-attacker").unwrap();
        let s = resolve_stack(&cast(
            &s,
            P0,
            &HOBBLE,
            vec![Target::Object(held)],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), 1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[attacker], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
                || s.turn.step == Step::EndOfCombat
        });
        let ok = matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            && apply(
                &s,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: held,
                        attacker,
                    }],
                )
                .build(),
                &ApplyFlags::NONE,
            )
            .is_ok();
        assert_eq!(ok, blocks, "{cost}");
    }
}

#[test]
fn hobble_stops_the_enchanted_creature_attacking() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[HOBBLE])
            .permanent(P0, cards_10_creature("test-10-held", "{G}"))
            .permanent(P0, cards_10_creature("test-10-free", "{G}"))
            .unknown_library(P0, 2),
        P0,
        "{2}{W}",
    )
    .build();
    let held = s.find_on_battlefield_named(P0, "test-10-held").unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &HOBBLE,
        vec![Target::Object(held)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P0, &[held], P1).is_err());
    let free = s.find_on_battlefield_named(P0, "test-10-free").unwrap();
    assert!(try_declare_attack(&s, P0, &[free], P1).is_ok());
}

// Ruling: no card is drawn if the target is illegal on resolution.
#[test]
fn aura_blast_with_no_legal_target_draws_nothing() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[AURA_BLAST, AURA_BLAST])
            .permanent(
                P1,
                CardDefinition::enchantment(OracleId::new("test-10-ench"), "Ward", "{W}"),
            )
            .unknown_library(P0, 3),
        P0,
        "{2}{W}{W}",
    )
    .build();
    let target = vec![Target::Object(
        s.find_on_battlefield_named(P1, "Ward").unwrap(),
    )];
    let s = cast(&s, P0, &AURA_BLAST, target.clone(), Payment::from_pool());
    let s = cast(&s, P0, &AURA_BLAST, target, Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

fn pay(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

/// Honorable Scout: 2 life for each black and/or red creature of the chosen
/// opponent; a creature that's both counts once, and green ones don't.
#[test]
fn honorable_scout_gains_two_per_black_or_red_creature() {
    let s = Scenario::new()
        .hand(P0, &[HONORABLE_SCOUT])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(
            P1,
            &[HILL_GIANT, BLACK_KNIGHT, GRIZZLY_BEARS, RAKDOS_CACKLER],
        )
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HONORABLE_SCOUT,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 26);
}

/// March of Souls: every creature is destroyed, regeneration or not, and
/// each controller gets a flying 1/1 white Spirit for each of theirs.
#[test]
fn march_of_souls_replaces_each_creature_with_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_SOULS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BLACK_KNIGHT, FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &MARCH_OF_SOULS, vec![], Payment::from_pool()));
    let spirits = |p| {
        s.permanents_controlled_by(p)
            .into_iter()
            .filter(|id| {
                let c = s.characteristics(*id).unwrap();
                c.has_subtype("Spirit")
                    && c.power == Some(1)
                    && c.has_printed_keyword(Keyword::Flying)
            })
            .count()
    };
    assert_eq!(spirits(P0), 1);
    assert_eq!(spirits(P1), 2);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

fn chant(kick: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ORIMS_CHANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let additional = if kick {
        vec![AdditionalCost::Kicker { times: 1 }]
    } else {
        vec![]
    };
    resolve_top(&cast(
        &s,
        P0,
        &ORIMS_CHANT,
        vec![Target::Player(P1)],
        pay(additional),
    ))
}

/// Orim's Chant: the targeted player can't cast spells; unkicked, creatures
/// can still attack.
#[test]
fn orims_chant_stops_the_targeted_players_spells() {
    let s = chant(false);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = to_declare_attackers(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    attack(&s, P0, &[bears], P1);
}

/// Orim's Chant kicked: creatures can't attack this turn, ones arriving
/// later included (611.2c).
#[test]
fn kicked_orims_chant_stops_attacks() {
    let s = chant(true);
    let s = to_declare_attackers(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
}

/// Planeswalker's Mirth: the life gained is the revealed card's mana value;
/// with an empty hand, none.
#[test]
fn planeswalkers_mirth_gains_the_revealed_cards_mana_value() {
    for (hand, life) in [(vec![HILL_GIANT], 24), (vec![], 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[PLANESWALKERS_MIRTH])
            .hand(P1, &hand)
            .mana(P0, ManaType::White, 4)
            .build();
        let mirth = s.find_on_battlefield(P0, &PLANESWALKERS_MIRTH).unwrap();
        let s = activate(
            &s,
            P0,
            mirth,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).life, life);
        assert_eq!(s.player(P1).hand.len(), hand.len());
    }
}

/// Pollen Remedy: 3 damage prevented, divided; kicked (sacrifice a land), 6.
#[test]
fn pollen_remedy_prevents_three_or_six() {
    for (kick, total) in [(false, 3), (true, 6)] {
        let s = Scenario::new()
            .hand(P0, &[POLLEN_REMEDY, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .battlefield(P0, &[PLAINS])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Red, 2)
            .build();
        let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
        let additional = if kick {
            vec![
                AdditionalCost::Kicker { times: 1 },
                AdditionalCost::Sacrifice(plains),
            ]
        } else {
            vec![]
        };
        let wrong = if kick { 3 } else { 6 };
        assert!(
            try_cast(
                &s,
                P0,
                &POLLEN_REMEDY,
                vec![Target::Player(P0); wrong],
                pay(additional.clone())
            )
            .is_err()
        );
        let mut s = resolve_top(&cast(
            &s,
            P0,
            &POLLEN_REMEDY,
            vec![Target::Player(P0); total],
            pay(additional),
        ));
        assert_eq!(s.find_on_battlefield(P0, &PLAINS).is_none(), kick);
        for _ in 0..2 {
            s = resolve_top(&cast(
                &s,
                P0,
                &LIGHTNING_BOLT,
                vec![Target::Player(P0)],
                Payment::from_pool(),
            ));
        }
        assert_eq!(s.player(P0).life, 20 - (6 - total as i32));
    }
}

/// Samite Pilgrim: prevents damage equal to the basic land types among your
/// lands (two Plains and a Forest are two).
#[test]
fn samite_pilgrim_prevents_by_domain() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMITE_PILGRIM, HILL_GIANT, PLAINS, PLAINS, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pilgrim = s.find_on_battlefield(P0, &SAMITE_PILGRIM).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = activate(
        &s,
        P0,
        pilgrim,
        0,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

fn battlemage(kicks: &[usize]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SUNSCAPE_BATTLEMAGE])
        .battlefield(P1, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let additional = kicks.iter().map(|k| AdditionalCost::KickerAt(*k)).collect();
    resolve_top(&cast(&s, P0, &SUNSCAPE_BATTLEMAGE, vec![], pay(additional)))
}

/// Sunscape Battlemage: each kicker has its own enter trigger.
#[test]
fn sunscape_battlemage_triggers_by_kicker() {
    let none = battlemage(&[]);
    assert!(none.stack.is_empty() && none.pending.is_none());

    let green = battlemage(&[0]);
    let flyer = green.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let bears = green.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let green = if green.pending.is_some() {
        assert!(
            apply(
                &green,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        choose_targets(&green, P0, vec![Target::Object(flyer)])
    } else {
        green
    };
    let green = resolve_stack(&green);
    assert!(green.object(flyer).is_none());
    assert!(green.object(bears).is_some());
    assert_eq!(green.player(P0).hand.len(), 0);

    let blue = resolve_stack(&battlemage(&[1]));
    assert_eq!(blue.player(P0).hand.len(), 2);
    assert!(blue.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
}

/// Sunscape Familiar: green and blue spells cost {1} less (once for both);
/// the coloured part stays, others aren't reduced, and it can't attack.
#[test]
fn sunscape_familiar_reduces_green_and_blue_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSCAPE_FAMILIAR])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1);
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    let s = to_declare_attackers(&s);
    let familiar = s.find_on_battlefield(P0, &SUNSCAPE_FAMILIAR).unwrap();
    assert!(try_declare_attack(&s, P0, &[familiar], P1).is_err());
}

/// Surprise Deployment: only during combat; a nonwhite creature card goes
/// onto the battlefield and returns at the next end step.
#[test]
fn surprise_deployment_puts_and_returns_a_creature() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                SURPRISE_DEPLOYMENT,
                HILL_GIANT,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
            ],
        )
        .mana(P0, ManaType::White, 4)
        .build();
    assert!(try_cast(&s, P0, &SURPRISE_DEPLOYMENT, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(
            P0,
            &[
                SURPRISE_DEPLOYMENT,
                HILL_GIANT,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
            ],
        )
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SURPRISE_DEPLOYMENT,
        vec![],
        Payment::from_pool(),
    ));
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lions]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn lashknife_barrier_takes_one_off_damage_to_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LASHKNIFE_BARRIER, SHOCK, SHOCK])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LASHKNIFE_BARRIER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let bears = on_battlefield(&s, P1, &GRIZZLY_BEARS);
    let shock = |s: &GameState, t| {
        let t = vec![Target::Object(t)];
        resolve_stack(&cast(s, P0, &SHOCK, t, Payment::from_pool()))
    };
    let s = shock(&s, giant);
    assert_eq!(s.object(giant).unwrap().damage, 1);
    let s = shock(&s, bears);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn lashknife_barrier_leaves_nothing_of_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[LASHKNIFE_BARRIER, HILL_GIANT, PRODIGAL_SORCERER])
        .build();
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let tim = on_battlefield(&s, P0, &PRODIGAL_SORCERER);
    let i = ability_index(&s, tim, "1 damage");
    let t = vec![Target::Object(giant)];
    let s = resolve_stack(&activate(&s, P0, tim, i, t, Payment::default()).unwrap());
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

fn white_cast_one(s: &GameState, p: PlayerId, card: &OracleId, t: Vec<Target>) -> GameState {
    resolve_top(&cast(s, p, card, t, Payment::from_pool()))
}

/// Rules 601.2d / 608.2b: each target keeps its share when the other becomes
/// illegal; no targets at all is allowed (115.6).
#[test]
fn pollen_remedy_divides_among_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(
            P0,
            &[
                POLLEN_REMEDY,
                POLLEN_REMEDY,
                UNSUMMON,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
            ],
        )
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = Target::Object(on_battlefield(&s, P0, &GRIZZLY_BEARS));
    let me = Target::Player(P0);
    assert!(try_cast(&s, P0, &POLLEN_REMEDY, vec![], Payment::from_pool()).is_ok());
    let on = cast(
        &s,
        P0,
        &POLLEN_REMEDY,
        vec![bears, me, bears],
        Payment::from_pool(),
    );
    let r = resolve_top(&on);
    let r2 = white_cast_one(&r, P0, &LIGHTNING_BOLT, vec![bears]);
    assert!(r2.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let r2 = white_cast_one(&r2, P0, &LIGHTNING_BOLT, vec![me]);
    assert_eq!(r2.player(P0).life, 18);
    let gone = resolve_top(&white_cast_one(&on, P0, &UNSUMMON, vec![bears]));
    let gone = white_cast_one(&gone, P0, &LIGHTNING_BOLT, vec![me]);
    assert_eq!(gone.player(P0).life, 18);
}

/// "Return it only if it's on the battlefield."
#[test]
fn surprise_deployment_leaves_a_dead_creature_in_the_graveyard() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[SURPRISE_DEPLOYMENT, HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = white_cast_one(&s, P0, &SURPRISE_DEPLOYMENT, vec![]);
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let s = white_cast_one(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}
