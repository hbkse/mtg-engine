//! Behaviour tests for Ixalan (XLN) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn choose_targets_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Headwater Sentries, Shore Keeper and Wind Strider: printed numbers and
/// keywords.
#[test]
fn xln_blue_vanilla_and_keyword_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HEADWATER_SENTRIES, WIND_STRIDER, SHORE_KEEPER])
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let h = id(&HEADWATER_SENTRIES);
    assert_eq!((s.power(h), s.toughness(h)), (Some(2), Some(5)));
    let w = id(&WIND_STRIDER);
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(3)));
    assert!(s.has_keyword(w, Keyword::Flying));
    let k = id(&SHORE_KEEPER);
    assert_eq!((s.power(k), s.toughness(k)), (Some(0), Some(3)));
}

/// Wind Strider has flash: it can be cast on the opponent's turn.
#[test]
fn wind_strider_has_flash() {
    let s = Scenario::new()
        .hand(P0, &[WIND_STRIDER])
        .mana(P0, ManaType::Blue, 5)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &WIND_STRIDER, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &WIND_STRIDER).is_some());
}

/// Shore Keeper: the big activation sacrifices it and draws three.
#[test]
fn shore_keeper_draws_three() {
    let s = Scenario::new()
        .battlefield(P0, &[SHORE_KEEPER])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let keeper = s.find_on_battlefield(P0, &SHORE_KEEPER).unwrap();
    let i = ability_index(&s, keeper, "Draw three cards");
    let s = resolve_top(&activate(&s, P0, keeper, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &SHORE_KEEPER).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Arcane Adaptation: the chosen type is added to your creatures and to
/// creature cards in hand, not the opponent's.
#[test]
fn arcane_adaptation_adds_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ARCANE_ADAPTATION, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCANE_ADAPTATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Pirate");
    assert!(s.characteristics(bears).unwrap().has_subtype("Pirate"));
    assert!(s.characteristics(bears).unwrap().has_subtype("Bear"));
    assert!(s.characteristics(lions).unwrap().has_subtype("Pirate"));
    assert!(!s.characteristics(giant).unwrap().has_subtype("Pirate"));
}

/// Daring Saboteur: becomes unblockable for {2}{U}.
#[test]
fn daring_saboteur_can_become_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DARING_SABOTEUR])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let saboteur = s.find_on_battlefield(P0, &DARING_SABOTEUR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let blockable = advance_until(&attack(&s, P0, &[saboteur], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &blockable,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: saboteur
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
    let s = Scenario::new()
        .battlefield(P0, &[DARING_SABOTEUR, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let saboteur = s.find_on_battlefield(P0, &DARING_SABOTEUR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let i = ability_index(&s, saboteur, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, saboteur, i, vec![], Payment::tap(&islands)).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[saboteur], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || (s.turn.step == Step::CombatDamage && s.priority.is_some())
    });
    if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        assert!(
            apply(
                &s,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: giant,
                        attacker: saboteur
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
}

/// Daring Saboteur: combat damage to a player lets you loot.
#[test]
fn daring_saboteur_loots_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[DARING_SABOTEUR])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .build();
    let saboteur = s.find_on_battlefield(P0, &DARING_SABOTEUR).unwrap();
    let s = hit_unblocked(&s, saboteur);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    let bears = yes.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let yes = choose(&yes, P0, vec![bears]);
    assert!(yes.find_in_hand(P0, &FOREST).is_some());
    assert!(yes.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_hand(P0, &FOREST).is_none());
}

/// Deadeye Quartermaster: may fetch an Equipment (or Vehicle) card.
#[test]
fn deadeye_quartermaster_searches_for_equipment() {
    let s = Scenario::new()
        .hand(P0, &[DEADEYE_QUARTERMASTER])
        .library(P0, &[FOREST, PIRATES_CUTLASS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DEADEYE_QUARTERMASTER,
        vec![],
        Payment::from_pool(),
    )));
    let cutlass = find_in_library(&s, P0, &PIRATES_CUTLASS).unwrap();
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &PIRATES_CUTLASS).is_none());
    let s = choose(&option(&s, P0, 1), P0, vec![cutlass]);
    assert!(s.find_in_hand(P0, &PIRATES_CUTLASS).is_some());
}

/// Deeproot Waters: a Merfolk spell makes a hexproof Merfolk token, before
/// the spell resolves; other spells don't.
#[test]
fn deeproot_waters_makes_a_merfolk_per_merfolk_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPROOT_WATERS])
        .hand(P0, &[HEADWATER_SENTRIES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1, "no trigger");
    let s = cast(&s, P0, &HEADWATER_SENTRIES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Merfolk Token"), 1);
    assert!(s.find_on_battlefield(P0, &HEADWATER_SENTRIES).is_none());
    let token = s.find_on_battlefield_named(P0, "Merfolk Token").unwrap();
    assert!(s.has_keyword(token, Keyword::Hexproof));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HEADWATER_SENTRIES).is_some());
}

/// Depths of Desire: bounce a creature, make a Treasure.
#[test]
fn depths_of_desire_bounces_and_makes_a_treasure() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DEPTHS_OF_DESIRE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEPTHS_OF_DESIRE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// Dreamcaller Siren: with another Pirate it taps up to two target nonland
/// permanents; alone it doesn't trigger. It can block only fliers.
#[test]
fn dreamcaller_siren_taps_with_another_pirate() {
    let s = Scenario::new()
        .battlefield(P0, &[SAILOR_OF_MEANS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS, FOREST])
        .hand(P0, &[DREAMCALLER_SIREN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DREAMCALLER_SIREN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(choose_targets_refused(&s, vec![Target::Object(forest)]));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(giant), Target::Object(lions)],
    ));
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);

    let alone = Scenario::new()
        .hand(P0, &[DREAMCALLER_SIREN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let alone = resolve_top(&cast(
        &alone,
        P0,
        &DREAMCALLER_SIREN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        alone.stack.is_empty() && alone.pending.is_none(),
        "no Pirate"
    );
}

/// Dreamcaller Siren: the "if you control another Pirate" is rechecked as
/// the trigger resolves (rule 603.4).
#[test]
fn dreamcaller_siren_rechecks_its_condition_on_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[DEADEYE_TRACKER])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DREAMCALLER_SIREN, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let sailor = s.find_on_battlefield(P0, &DEADEYE_TRACKER).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DREAMCALLER_SIREN,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Object(giant)]);
    // In response, the other Pirate dies.
    let c = cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sailor)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &DEADEYE_TRACKER).is_none());
    let c = resolve_top(&c);
    assert!(!c.object(giant).unwrap().tapped, "the condition failed");
}

/// Dreamcaller Siren can block a flier but not a ground creature.
#[test]
fn dreamcaller_siren_blocks_only_fliers() {
    let play = |attacker: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, std::slice::from_ref(&attacker))
            .battlefield(P1, &[DREAMCALLER_SIREN])
            .build();
        let a = s.find_on_battlefield(P0, &attacker).unwrap();
        let siren = s.find_on_battlefield(P1, &DREAMCALLER_SIREN).unwrap();
        let s = advance_until(&attack(&s, P0, &[a], P1), |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: siren,
                    attacker: a,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(play(GRIZZLY_BEARS).is_err());
    assert!(play(AIR_ELEMENTAL).is_ok());
}

/// Entrancing Melody: gains control of a creature with mana value X.
#[test]
fn entrancing_melody_steals_a_creature_with_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[ENTRANCING_MELODY])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ENTRANCING_MELODY,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 4, X is 0"
    );
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ENTRANCING_MELODY,
        vec![Target::Object(bears)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Favorable Winds: your fliers get +1/+1, nothing else does.
#[test]
fn favorable_winds_pumps_your_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[FAVORABLE_WINDS, AIR_ELEMENTAL, GRIZZLY_BEARS])
        .battlefield(P1, &[SKYBLADE_OF_THE_LEGION])
        .build();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SKYBLADE_OF_THE_LEGION).unwrap();
    assert_eq!((s.power(air), s.toughness(air)), (Some(5), Some(5)));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(1));
}

/// Fleet Swallower: the targeted player mills half their library, rounded
/// up.
#[test]
fn fleet_swallower_mills_half_rounded_up() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FLEET_SWALLOWER])
        .library(P1, &[FOREST; 5])
        .build();
    let swallower = s.find_on_battlefield(P0, &FLEET_SWALLOWER).unwrap();
    let s = attack(&s, P0, &[swallower], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Herald of Secret Streams: creatures you control with +1/+1 counters
/// can't be blocked; others can.
#[test]
fn herald_of_secret_streams_makes_countered_creatures_unblockable() {
    let play = |counters: u32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HERALD_OF_SECRET_STREAMS, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, counters)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = advance_until(&attack(&s, P0, &[bears], P1), |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
                || (s.turn.step == Step::CombatDamage && s.priority.is_some())
        });
        if !matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
            return false;
        }
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: giant,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(play(0), "no counter: can be blocked");
    assert!(!play(1), "a counter: can't be blocked");
}

/// Lookout's Dispersal: counters a spell unless its controller pays {4};
/// costs {1} less with a Pirate.
#[test]
fn lookouts_dispersal_counters_unless_four_is_paid() {
    let setup = |pirate: bool| {
        let mut s = Scenario::new()
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LOOKOUTS_DISPERSAL])
            .mana(P1, ManaType::Green, 6)
            .mana(P0, ManaType::Blue, 2)
            .active_player(P1);
        if pirate {
            s = s.battlefield(P0, &[SAILOR_OF_MEANS]);
        }
        let s = s.build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let no_pirate = setup(false);
    let target = spell_at(&no_pirate, 0);
    assert!(
        try_cast(
            &no_pirate,
            P0,
            &LOOKOUTS_DISPERSAL,
            vec![Target::Object(target)],
            Payment::from_pool()
        )
        .is_err(),
        "full price without a Pirate"
    );
    let s = setup(true);
    let target = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOOKOUTS_DISPERSAL,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    let declined = pay(&s, P1, None);
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    let paid = resolve_top(&paid);
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Spell Swindle: counters a spell and makes Treasures equal to its mana
/// value.
#[test]
fn spell_swindle_counters_and_makes_treasures() {
    let s = Scenario::new()
        .hand(P1, &[HILL_GIANT])
        .hand(P0, &[SPELL_SWINDLE])
        .mana(P1, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 5)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let target = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELL_SWINDLE,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 4);
}

/// Spell Swindle: an X spell's mana value includes the X chosen on the
/// stack (ruling).
#[test]
fn spell_swindle_counts_the_x_of_the_countered_spell() {
    let s = Scenario::new()
        .hand(P1, &[FIREBALL])
        .hand(P0, &[SPELL_SWINDLE])
        .mana(P1, ManaType::Red, 4)
        .mana(P0, ManaType::Blue, 5)
        .active_player(P1)
        .build();
    let s = cast_x(
        &s,
        P1,
        &FIREBALL,
        vec![Target::Player(P0)],
        3,
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let target = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELL_SWINDLE,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FIREBALL).is_some());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(
        count_named(&s, P0, "Treasure Token"),
        4,
        "{{X}}{{R}} with X = 3"
    );
}

/// Spell Swindle: a spell that can't be countered resolves, but the
/// Treasures are still created.
#[test]
fn spell_swindle_makes_treasures_for_an_uncounterable_spell() {
    let s = Scenario::new()
        .hand(P1, &[CARNAGE_TYRANT])
        .hand(P0, &[SPELL_SWINDLE])
        .mana(P1, ManaType::Green, 6)
        .mana(P0, ManaType::Blue, 5)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &CARNAGE_TYRANT, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let target = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELL_SWINDLE,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &CARNAGE_TYRANT).is_some());
    assert_eq!(count_named(&s, P0, "Treasure Token"), 6);
}

/// Navigator's Ruin: the end-step mill happens only if you attacked.
#[test]
fn navigators_ruin_mills_four_after_an_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NAVIGATORS_RUIN, GRIZZLY_BEARS])
        .library(P1, &[FOREST; 6])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P0, &[bears], P1);
    let attacked = advance_until(&attacked, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let attacked = resolve_top(&choose_targets(&attacked, P0, vec![Target::Player(P1)]));
    assert_eq!(attacked.player(P1).library.len(), 2);

    let quiet = Scenario::new()
        .battlefield(P0, &[NAVIGATORS_RUIN])
        .library(P1, &[FOREST; 6])
        .build();
    let quiet = advance_until(&quiet, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(quiet.stack.is_empty());
    assert_eq!(quiet.player(P1).library.len(), 6);
}

/// One With the Wind: +2/+2 and flying.
#[test]
fn one_with_the_wind_gives_flying_and_two_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ONE_WITH_THE_WIND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ONE_WITH_THE_WIND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Overflowing Insight: the target player draws seven.
#[test]
fn overflowing_insight_draws_seven() {
    let s = Scenario::new()
        .hand(P0, &[OVERFLOWING_INSIGHT])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERFLOWING_INSIGHT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 7);
}

/// Perilous Voyage: bounces a nonland permanent you don't control; scry 2
/// only for mana value 2 or less.
#[test]
fn perilous_voyage_scries_for_cheap_permanents() {
    let play = |target: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[target.clone(), FOREST])
            .hand(P0, &[PERILOUS_VOYAGE])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let t = s.find_on_battlefield(P1, &target).unwrap();
        let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
        let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        for bad in [forest, mine] {
            assert!(
                try_cast(
                    &s,
                    P0,
                    &PERILOUS_VOYAGE,
                    vec![Target::Object(bad)],
                    Payment::from_pool()
                )
                .is_err()
            );
        }
        let s = resolve_top(&cast(
            &s,
            P0,
            &PERILOUS_VOYAGE,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_hand(P1, &target).is_some());
        s
    };
    let cheap = play(SAVANNAH_LIONS);
    assert!(matches!(
        cheap.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let dear = play(HILL_GIANT);
    assert!(dear.pending.is_none());
}

/// Pirate's Prize, Prosperous Pirates and Sailor of Means make Treasures.
#[test]
fn pirates_make_treasures() {
    let s = Scenario::new()
        .hand(P0, &[PIRATES_PRIZE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &PIRATES_PRIZE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);

    let s = Scenario::new()
        .hand(P0, &[PROSPEROUS_PIRATES])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PROSPEROUS_PIRATES,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 2);

    let s = Scenario::new()
        .hand(P0, &[SAILOR_OF_MEANS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SAILOR_OF_MEANS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// River Sneak: can't be blocked; another Merfolk entering pumps it, a
/// non-Merfolk doesn't.
#[test]
fn river_sneak_grows_when_merfolk_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVER_SNEAK])
        .hand(P0, &[HEADWATER_SENTRIES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let sneak = s.find_on_battlefield(P0, &RIVER_SNEAK).unwrap();
    let after_bears = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(after_bears.stack.is_empty());
    assert_eq!(after_bears.power(sneak), Some(1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEADWATER_SENTRIES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.power(sneak), s.toughness(sneak)), (Some(2), Some(2)));
}

/// River Sneak can't be blocked.
#[test]
fn river_sneak_is_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RIVER_SNEAK])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let sneak = s.find_on_battlefield(P0, &RIVER_SNEAK).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&attack(&s, P0, &[sneak], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || (s.turn.step == Step::CombatDamage && s.priority.is_some())
    });
    if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        assert!(
            apply(
                &s,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: giant,
                        attacker: sneak
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
}

/// Run Aground: puts an artifact or creature on top of its owner's library.
#[test]
fn run_aground_puts_a_creature_on_top() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .library(P1, &[ISLAND])
        .hand(P0, &[RUN_AGROUND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RUN_AGROUND,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUN_AGROUND,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let top = *s.player(P1).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant");
}

/// Search for Azcanta: surveils each upkeep and may transform with seven
/// cards in the graveyard.
#[test]
fn search_for_azcanta_transforms_with_seven_cards() {
    let upkeep = |graveyard: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[SEARCH_FOR_AZCANTA_AZCANTA_THE_SUNKEN_RUIN])
            .graveyard(P0, &vec![FOREST; graveyard])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        keep_all(&resolve_top(&s))
    };
    let seven = upkeep(7);
    let azcanta = seven
        .find_on_battlefield_named(P0, "Search for Azcanta")
        .unwrap();
    let transformed = option(&seven, P0, 1);
    assert_eq!(face_name(&transformed, azcanta), "Azcanta, the Sunken Ruin");
    let declined = option(&seven, P0, 0);
    assert_eq!(face_name(&declined, azcanta), "Search for Azcanta");
    let six = upkeep(6);
    assert!(six.pending.is_none(), "no transform choice");
}

/// Azcanta, the Sunken Ruin: taps for {U}; digs for a noncreature,
/// nonland card.
#[test]
fn azcanta_digs_for_a_noncreature_nonland_card() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[SEARCH_FOR_AZCANTA_AZCANTA_THE_SUNKEN_RUIN])
        .library(
            P0,
            &[GRIZZLY_BEARS, ISLAND, LIGHTNING_STRIKE, FOREST, SHOCK],
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let azcanta = s
        .find_on_battlefield(P0, &SEARCH_FOR_AZCANTA_AZCANTA_THE_SUNKEN_RUIN)
        .unwrap();
    let mana = activate(&s, P0, azcanta, 0, vec![], Payment::default()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Blue), 4);
    let i = ability_index(&s, azcanta, "Look at the top four");
    let s = resolve_top(&activate(&s, P0, azcanta, i, vec![], Payment::from_pool()).unwrap());
    let strike = find_in_library(&s, P0, &LIGHTNING_STRIKE).unwrap();
    let s = choose(&s, P0, vec![strike]);
    assert!(s.find_in_hand(P0, &LIGHTNING_STRIKE).is_some());
    assert!(find_in_library(&s, P0, &SHOCK).is_some(), "the fifth card");
}

/// Shaper Apprentice: flies only while you control another Merfolk.
#[test]
fn shaper_apprentice_flies_with_another_merfolk() {
    let alone = Scenario::new()
        .battlefield(P0, &[SHAPER_APPRENTICE])
        .build();
    let a = alone.find_on_battlefield(P0, &SHAPER_APPRENTICE).unwrap();
    assert!(!alone.has_keyword(a, Keyword::Flying));
    let with = Scenario::new()
        .battlefield(P0, &[SHAPER_APPRENTICE, HEADWATER_SENTRIES])
        .build();
    let a = with.find_on_battlefield(P0, &SHAPER_APPRENTICE).unwrap();
    assert!(with.has_keyword(a, Keyword::Flying));
    let theirs = Scenario::new()
        .battlefield(P0, &[SHAPER_APPRENTICE])
        .battlefield(P1, &[HEADWATER_SENTRIES])
        .build();
    let a = theirs.find_on_battlefield(P0, &SHAPER_APPRENTICE).unwrap();
    assert!(!theirs.has_keyword(a, Keyword::Flying));
}

/// Shipwreck Looter: with raid you may loot as it enters.
#[test]
fn shipwreck_looter_loots_with_raid() {
    let cast_looter = |raid: bool| {
        let s = Scenario::new()
            .hand(P0, &[SHIPWRECK_LOOTER, ISLAND])
            .library(P0, &[FOREST])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Blue, 2)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &SHIPWRECK_LOOTER,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = cast_looter(true);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    let island = yes.find_in_hand(P0, &ISLAND).unwrap();
    let yes = choose(&yes, P0, vec![island]);
    assert!(yes.find_in_hand(P0, &FOREST).is_some());
    assert!(yes.find_in_graveyard(P0, &ISLAND).is_some());
    let none = cast_looter(false);
    assert!(none.stack.is_empty() && none.pending.is_none());
}

/// Siren Lookout: flies and explores.
#[test]
fn siren_lookout_explores() {
    let s = Scenario::new()
        .hand(P0, &[SIREN_LOOKOUT])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SIREN_LOOKOUT,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![]);
    let lookout = s.find_on_battlefield(P0, &SIREN_LOOKOUT).unwrap();
    assert!(s.has_keyword(lookout, Keyword::Flying));
    assert_eq!((s.power(lookout), s.toughness(lookout)), (Some(2), Some(3)));
}

/// Siren's Ruse: blinks your creature; draws only for a Pirate.
#[test]
fn sirens_ruse_draws_for_a_pirate() {
    let play = |creature: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[creature.clone(), GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SIRENS_RUSE])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let c = s.find_on_battlefield(P0, &creature).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &SIRENS_RUSE,
                vec![Target::Object(giant)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &SIRENS_RUSE,
            vec![Target::Object(c)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P0, &creature).is_some());
        assert_ne!(
            s.find_on_battlefield(P0, &creature),
            Some(c),
            "a new object"
        );
        s
    };
    let pirate = play(SAILOR_OF_MEANS);
    assert!(pirate.find_in_hand(P0, &FOREST).is_some());
    let other = play(WIND_STRIDER);
    assert!(other.find_in_hand(P0, &FOREST).is_none());
}

/// Storm Fleet Aerialist: enters with a +1/+1 counter only after you
/// attacked.
#[test]
fn storm_fleet_aerialist_has_raid() {
    let play = |raid: bool| {
        let s = Scenario::new()
            .hand(P0, &[STORM_FLEET_AERIALIST])
            .attacked_this_turn(raid)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &STORM_FLEET_AERIALIST,
            vec![],
            Payment::from_pool(),
        ));
        let id = s.find_on_battlefield(P0, &STORM_FLEET_AERIALIST).unwrap();
        assert!(s.has_keyword(id, Keyword::Flying));
        (s.power(id), s.toughness(id))
    };
    assert_eq!(play(true), (Some(2), Some(3)));
    assert_eq!(play(false), (Some(1), Some(2)));
}

/// Storm Sculptor: must return a creature you control, itself if it's the
/// only one.
#[test]
fn storm_sculptor_returns_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[STORM_SCULPTOR])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STORM_SCULPTOR,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &STORM_SCULPTOR).is_some());

    let alone = Scenario::new()
        .hand(P0, &[STORM_SCULPTOR])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let alone = resolve_top(&resolve_top(&cast(
        &alone,
        P0,
        &STORM_SCULPTOR,
        vec![],
        Payment::from_pool(),
    )));
    assert!(alone.find_in_hand(P0, &STORM_SCULPTOR).is_some());
}

/// Tempest Caller: taps every creature the target opponent controls.
#[test]
fn tempest_caller_taps_all_their_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[TEMPEST_CALLER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &TEMPEST_CALLER, vec![], Payment::from_pool()));
    assert!(choose_targets_refused(&s, vec![Target::Player(P0)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Watertrap Weaver: taps a creature, which skips its controller's next
/// untap step only.
#[test]
fn watertrap_weaver_freezes_a_creature_for_one_untap() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WATERTRAP_WEAVER])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WATERTRAP_WEAVER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.object(giant).unwrap().tapped, "skipped its untap step");
    let s = advance_until(&s, |s| {
        s.turn.number >= 4 && s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!s.object(giant).unwrap().tapped, "untaps the turn after");
}

/// Castaway's Despair: taps the creature and keeps it tapped.
#[test]
fn castaways_despair_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CASTAWAYS_DESPAIR])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CASTAWAYS_DESPAIR,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number >= 4 && s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(giant).unwrap().tapped);
}

/// Grasping Current: bounces up to two creatures and fetches Jace.
#[test]
fn grasping_current_bounces_and_finds_jace() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[GRASPING_CURRENT])
        .library(P0, &[FOREST, JACE_INGENIOUS_MIND_MAGE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRASPING_CURRENT,
        vec![Target::Object(giant), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    let s = option(&s, P0, 0);
    let jace = find_in_library(&s, P0, &JACE_INGENIOUS_MIND_MAGE).unwrap();
    let s = choose(&s, P0, vec![jace]);
    assert!(s.find_in_hand(P0, &JACE_INGENIOUS_MIND_MAGE).is_some());
}

/// Jace's Sentinel: +1/+0 and unblockable with a Jace of yours.
#[test]
fn jaces_sentinel_needs_your_jace() {
    let with = Scenario::new()
        .battlefield(P0, &[JACES_SENTINEL, JACE_INGENIOUS_MIND_MAGE])
        .build();
    let sentinel = with.find_on_battlefield(P0, &JACES_SENTINEL).unwrap();
    assert_eq!(with.power(sentinel), Some(2));
    let without = Scenario::new()
        .battlefield(P0, &[JACES_SENTINEL])
        .battlefield(P1, &[JACE_INGENIOUS_MIND_MAGE])
        .build();
    let sentinel = without.find_on_battlefield(P0, &JACES_SENTINEL).unwrap();
    assert_eq!(without.power(sentinel), Some(1));
}

/// Jace, Ingenious Mind-Mage: draws, untaps, and at nine takes three
/// creatures.
#[test]
fn jace_ingenious_mind_mage_abilities() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[JACE_INGENIOUS_MIND_MAGE])
        .library(P0, &[FOREST])
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_INGENIOUS_MIND_MAGE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let draw = ability_index(&s, jace, "Draw a card");
    let drawn = resolve_top(&activate(&s, P0, jace, draw, vec![], Payment::default()).unwrap());
    assert!(drawn.find_in_hand(P0, &FOREST).is_some());
    let untap = ability_index(&s, jace, "Untap all");
    let untapped = resolve_top(&activate(&s, P0, jace, untap, vec![], Payment::default()).unwrap());
    assert!(!untapped.object(bears).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[JACE_INGENIOUS_MIND_MAGE])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .counters(P0, &JACE_INGENIOUS_MIND_MAGE, CounterKind::Loyalty, 4)
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_INGENIOUS_MIND_MAGE)
        .unwrap();
    let steal = ability_index(&s, jace, "Gain control");
    let targets: Vec<Target> = [HILL_GIANT, SAVANNAH_LIONS]
        .iter()
        .map(|c| Target::Object(s.find_on_battlefield(P1, c).unwrap()))
        .collect();
    let s = resolve_top(&activate(&s, P0, jace, steal, targets, Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Kopala: an opponent's spell or ability that targets a Merfolk Kopala's
/// controller controls costs {2} more (once, however many Merfolk); one
/// targeting a non-Merfolk doesn't.
#[test]
fn kopala_warden_of_waves_taxes_spells_and_abilities_targeting_merfolk() {
    let zap = CardDefinition::instant(OracleId::new("xln-u-zap"), "Test Zap", "{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0));
    let tapper = CardDefinition::artifact(OracleId::new("xln-u-tapper"), "Test Tapper", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{1}: Tap target creature."),
        );
    let board = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[KOPALA_WARDEN_OF_WAVES])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .card_in_hand(P1, zap.clone())
            .permanent(P1, tapper.clone())
            .mana(P1, ManaType::Red, mana)
            .active_player(P1)
            .build()
    };
    let s = board(2);
    let kopala = s.find_on_battlefield(P0, &KOPALA_WARDEN_OF_WAVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P1, "Test Zap").unwrap();
    assert!(
        cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(kopala)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = board(3);
    let card = s.find_in_hand_named(P1, "Test Zap").unwrap();
    let kopala = s.find_on_battlefield(P0, &KOPALA_WARDEN_OF_WAVES).unwrap();
    assert!(
        cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(kopala)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let tapper = s.find_on_battlefield_named(P1, "Test Tapper").unwrap();
    let after = activate(
        &s,
        P1,
        tapper,
        0,
        vec![Target::Object(kopala)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(after.player(P1).mana_pool.total(), 0, "{{1}} + {{2}}");
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let after = activate(
        &s,
        P1,
        tapper,
        0,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(after.player(P1).mana_pool.total(), 2);
}

/// Jace, Cunning Castaway's +1: two creatures dealing combat damage at once
/// loot once (rules 603.7b, 603.2c); −2 makes an Illusion; −5 two
/// nonlegendary copies of Jace.
#[test]
fn jace_cunning_castaway_loots_once_per_combat_damage_batch() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_CUNNING_CASTAWAY, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_CUNNING_CASTAWAY).unwrap();
    let idx = ability_index(&s, jace, "+1");
    let s = resolve_top(&activate(&s, P0, jace, idx, vec![], Payment::default()).unwrap());
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &bears, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.stack.len(), 1, "one loot for both creatures");
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        let card = s.player(P0).hand[0];
        s = choose(&s, P0, vec![card]);
    }
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn jace_cunning_castaway_makes_an_illusion_or_two_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_CUNNING_CASTAWAY])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_CUNNING_CASTAWAY).unwrap();
    let idx = ability_index(&s, jace, "Illusion");
    let after = resolve_top(&activate(&s, P0, jace, idx, vec![], Payment::default()).unwrap());
    assert_eq!(after.battlefield.len(), 2);
    assert_eq!(
        after.object(jace).unwrap().counter(&CounterKind::Loyalty),
        1
    );
    let s = Scenario::new()
        .battlefield(P0, &[JACE_CUNNING_CASTAWAY])
        .counters(P0, &JACE_CUNNING_CASTAWAY, CounterKind::Loyalty, 2)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_CUNNING_CASTAWAY).unwrap();
    let idx = ability_index(&s, jace, "copies of Jace");
    let after = resolve_top(&activate(&s, P0, jace, idx, vec![], Payment::default()).unwrap());
    // Jace is at 0 loyalty and goes; the two copies stay (not legendary).
    let copies = after.find_all_on_battlefield(P0, &JACE_CUNNING_CASTAWAY);
    assert_eq!(copies.len(), 2);
}

/// Jace, Cunning Castaway -5: the copies enter with Jace's printed loyalty
/// (3) and each can activate a loyalty ability the turn they enter.
#[test]
fn jace_cunning_castaway_copies_have_three_loyalty_and_activate() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_CUNNING_CASTAWAY])
        .counters(P0, &JACE_CUNNING_CASTAWAY, CounterKind::Loyalty, 2)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_CUNNING_CASTAWAY).unwrap();
    let idx = ability_index(&s, jace, "copies of Jace");
    let s = resolve_top(&activate(&s, P0, jace, idx, vec![], Payment::default()).unwrap());
    let copies = s.find_all_on_battlefield(P0, &JACE_CUNNING_CASTAWAY);
    assert_eq!(copies.len(), 2);
    for c in &copies {
        assert_eq!(s.object(*c).unwrap().counter(&CounterKind::Loyalty), 3);
    }
    let mut s = s;
    for c in &copies {
        let i = ability_index(&s, *c, "Illusion");
        s = resolve_top(&activate(&s, P0, *c, i, vec![], Payment::default()).unwrap());
        assert_eq!(s.object(*c).unwrap().counter(&CounterKind::Loyalty), 1);
    }
    assert_eq!(count_named(&s, P0, "Illusion Token"), 2);
}

/// Siren Stormtamer counters a spell that targets its controller's
/// creature, but not one that targets an opponent's.
#[test]
fn siren_stormtamer_counters_a_spell_targeting_your_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SIREN_STORMTAMER, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let siren = s.find_on_battlefield(P0, &SIREN_STORMTAMER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let idx = ability_index(&s, siren, "Counter target");
    let at_elves = act(
        &cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        ),
        GameAction::pass(P1),
    );
    let bolt = at_elves.stack.last().unwrap().source_object();
    assert!(
        activate(
            &at_elves,
            P0,
            siren,
            idx,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let at_bears = act(
        &cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ),
        GameAction::pass(P1),
    );
    let bolt = at_bears.stack.last().unwrap().source_object();
    let s = resolve_top(
        &activate(
            &at_bears,
            P0,
            siren,
            idx,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SIREN_STORMTAMER).is_none());
}

/// Siren's Ruse: a token Pirate is exiled and ceases to exist, yet the
/// "exiled this way" Pirate still draws a card; a non-Pirate token doesn't.
#[test]
fn sirens_ruse_draws_for_a_pirate_token() {
    let play = |subtype: &str| {
        let token = CardDefinition::creature_token("Test Token", &[Color::Blue], &[subtype], 1, 1);
        let s = Scenario::new()
            .permanent(P0, token)
            .hand(P0, &[SIRENS_RUSE])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let t = s.find_on_battlefield_named(P0, "Test Token").unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SIRENS_RUSE,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield_named(P0, "Test Token").is_none());
        s
    };
    assert!(play("Pirate").find_in_hand(P0, &FOREST).is_some());
    assert!(play("Merfolk").find_in_hand(P0, &FOREST).is_none());
}
