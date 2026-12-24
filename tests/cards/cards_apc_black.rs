//! Behaviour tests for the black Apocalypse (APC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn dead_ringers_destroys_two_creatures_of_exactly_the_same_colors() {
    let s = Scenario::new()
        .battlefield(
            P1,
            &[
                GRIZZLY_BEARS,
                ELVISH_VISIONARY,
                WATCHWOLF,
                ORNITHOPTER,
                DARKSTEEL_MYR,
            ],
        )
        .battlefield(P0, &[ORNITHOPTER, SCATHE_ZOMBIES])
        .hand(P0, &[DEAD_RINGERS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let id = |p, card: &OracleId| colours_on(&s, p, card);
    let cast_on = |a: ObjectId, b: ObjectId| {
        let targets = vec![Target::Object(a), Target::Object(b)];
        let s = cast(&s, P0, &DEAD_RINGERS, targets, Payment::from_pool());
        let s = resolve_stack(&s);
        (s.object(a).is_none(), s.object(b).is_none())
    };
    let bears = id(P1, &GRIZZLY_BEARS);
    assert_eq!(cast_on(bears, id(P1, &ELVISH_VISIONARY)), (true, true));
    assert_eq!(cast_on(bears, id(P1, &WATCHWOLF)), (false, false));
    assert_eq!(cast_on(bears, id(P1, &ORNITHOPTER)), (false, false));
    let thopters = (id(P1, &ORNITHOPTER), id(P0, &ORNITHOPTER));
    assert_eq!(cast_on(thopters.0, thopters.1), (true, true));
    let illegal = |targets| try_cast(&s, P0, &DEAD_RINGERS, targets, Payment::from_pool()).is_err();
    assert!(illegal(vec![Target::Object(bears), Target::Object(bears)]));
    assert!(illegal(vec![
        Target::Object(bears),
        Target::Object(id(P0, &SCATHE_ZOMBIES)),
    ]));
}

#[test]
fn dead_ringers_does_nothing_with_one_target_gone() {
    // Rule 608.2b: the missing one's colors can't be determined.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, ELVISH_VISIONARY])
        .hand(P0, &[DEAD_RINGERS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Black, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    let elf = colours_on(&s, P1, &ELVISH_VISIONARY);
    for targets in [[bears, elf], [elf, bears]] {
        let targets = targets.map(Target::Object).to_vec();
        let s = cast(&s, P0, &DEAD_RINGERS, targets, Payment::from_pool());
        let s = act(&s, GameAction::pass(P0));
        let shock = vec![Target::Object(elf)];
        let s = resolve_stack(&cast(&s, P1, &SHOCK, shock, Payment::from_pool()));
        assert!(s.object(elf).is_none());
        assert!(s.object(bears).is_some());
    }
}

#[test]
fn mind_extraction_discards_the_cards_of_the_sacrificed_creatures_colors() {
    let discarded = |creature: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&creature))
            .hand(P0, &[MIND_EXTRACTION])
            .hand(
                P1,
                &[
                    GIANT_GROWTH,
                    HEALING_SALVE,
                    WATCHWOLF,
                    SHOCK,
                    SOL_RING,
                    FOREST,
                ],
            )
            .mana(P0, ManaType::Black, 3)
            .build();
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(colours_on(&s, P0, &creature))],
            ..Payment::from_pool()
        };
        let targets = vec![Target::Player(P1)];
        // The sacrifice isn't optional.
        assert!(
            try_cast(
                &s,
                P0,
                &MIND_EXTRACTION,
                targets.clone(),
                Payment::from_pool()
            )
            .is_err()
        );
        let s = resolve_stack(&cast(&s, P0, &MIND_EXTRACTION, targets, payment));
        let mut names: Vec<String> = s
            .player(P1)
            .graveyard
            .iter()
            .map(|c| s.object(*c).unwrap().card.name.clone())
            .collect();
        names.sort();
        names
    };
    assert_eq!(discarded(GRIZZLY_BEARS), ["Giant Growth", "Watchwolf"]);
    assert_eq!(
        discarded(WATCHWOLF),
        ["Giant Growth", "Healing Salve", "Watchwolf"]
    );
    assert!(discarded(ORNITHOPTER).is_empty());
}

use mtg_engine::turn::Step;

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Suppress cast by P0 on `target`, and the game run to the return.
fn choices_suppress(target: PlayerId) -> (u32, GameState) {
    let s = pool_for(Scenario::new(), P0, "{2}{B}")
        .turn(3)
        .hand(P0, &[SUPPRESS, SOL_RING])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = choices_cast(&s, &SUPPRESS, vec![Target::Player(target)]);
    assert!(s.player(target).hand.is_empty());
    assert!(s.exile.iter().all(|id| s.object(*id).unwrap().face_down));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    let drawn = s.player(target).hand.len();
    let turn = s.turn.number;
    let s = resolve_top(&s);
    assert!(s.exile.is_empty());
    assert_eq!(
        s.player(target).hand.len(),
        drawn + if target == P1 { 2 } else { 1 }
    );
    (turn, s)
}

// ----- Suppress -----

/// The hand comes back at the end step of that player's next turn: not
/// this turn's, even for the player whose turn it is.
#[test]
fn suppress_returns_the_hand_in_that_players_next_turn() {
    let (turn, s) = choices_suppress(P1);
    assert_eq!(turn, 4);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let (turn, s) = choices_suppress(P0);
    assert_eq!(turn, 5);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

/// Pays from the pool, kicked with the kickers at these positions.
fn costs_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn costs_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    let c = s.characteristics(id).unwrap();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// Necravolver: {1}{G} two counters and trample, {W} one and "Whenever this
/// creature deals damage, you gain that much life."
#[test]
fn costs_necravolver_kickers() {
    let run = |kickers: &[usize]| {
        let s = Scenario::new()
            .hand(P0, &[NECRAVOLVER])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Black, 4)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &NECRAVOLVER, vec![], costs_kick(kickers)));
        let id = s.find_on_battlefield(P0, &NECRAVOLVER).unwrap();
        let (power, trample) = (costs_pt(&s, id).0, s.has_keyword(id, Keyword::Trample));
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::DeclareAttackers
        });
        let s = attack(&s, P0, &[id], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        (power, trample, s.player(P0).life - 20)
    };
    assert_eq!(run(&[]), (2, false, 0));
    assert_eq!(run(&[0]), (4, true, 0));
    assert_eq!(run(&[1]), (3, false, 3));
    assert_eq!(run(&[0, 1]), (5, true, 5));
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

#[test]
fn zombie_boa_destroys_blockers_of_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOMBIE_BOA])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let boa = on_battlefield(&s, P0, &ZOMBIE_BOA);
    let i = ability_index(&s, boa, "Choose a color");
    let s = activate(&s, P0, boa, i, vec![], Payment::from_pool()).unwrap();
    let s = option(&resolve_top(&s), P0, 4);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[boa], P1));
    let blocks = [GRIZZLY_BEARS, HILL_GIANT]
        .map(|c| BlockDeclaration {
            blocker: on_battlefield(&s, P1, &c),
            attacker: boa,
        })
        .to_vec();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    on_battlefield(&s, P1, &HILL_GIANT);
}

#[test]
fn zombie_boa_activates_only_as_a_sorcery() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ZOMBIE_BOA])
        .mana(P0, ManaType::Black, 2)
        .build();
    let boa = on_battlefield(&s, P0, &ZOMBIE_BOA);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, boa, "Choose a color");
    assert!(activate(&s, P0, boa, i, vec![], Payment::from_pool()).is_err());
}

fn cards_16_black_use(
    s: &GameState,
    card: &OracleId,
    text: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let source = colours_on(s, P0, card);
    activate(
        s,
        P0,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

#[test]
fn desolation_angel_destroys_your_lands_or_all_lands_when_kicked() {
    let cast_it = |kicked: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
            .battlefield(P1, &[ISLAND])
            .hand(P0, &[DESOLATION_ANGEL])
            .mana(P0, ManaType::Black, 5)
            .mana(P0, ManaType::White, if kicked { 2 } else { 0 })
            .build();
        let additional = if kicked {
            vec![AdditionalCost::Kicker { times: 1 }]
        } else {
            vec![]
        };
        let payment = Payment {
            additional,
            ..Payment::from_pool()
        };
        let s = resolve_stack(&cast(&s, P0, &DESOLATION_ANGEL, vec![], payment));
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
        assert!(s.find_on_battlefield(P0, &DESOLATION_ANGEL).is_some());
        (
            s.find_on_battlefield(P0, &FOREST).is_some(),
            s.find_on_battlefield(P1, &ISLAND).is_some(),
        )
    };
    assert_eq!(cast_it(false), (false, true));
    assert_eq!(cast_it(true), (false, false));
}

#[test]
fn foul_presence_shrinks_and_grants_a_shrinking_ability() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .attached(P1, &FOUL_PRESENCE, P0, &AIR_ELEMENTAL)
        .build();
    let elemental = colours_on(&s, P0, &AIR_ELEMENTAL);
    assert_eq!(s.power(elemental), Some(3));
    assert_eq!(s.toughness(elemental), Some(3));
    let lions = colours_on(&s, P1, &SAVANNAH_LIONS);
    let targets = vec![Target::Object(lions)];
    let s = cards_16_black_use(&s, &AIR_ELEMENTAL, "-1/-1", targets, Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.object(lions).is_none());
}

#[test]
fn grave_defiler_takes_the_zombies_and_regenerates() {
    let s = Scenario::new()
        .hand(P0, &[GRAVE_DEFILER])
        .library(
            P0,
            &[SCATHE_ZOMBIES, GRIZZLY_BEARS, SCATHE_ZOMBIES, FOREST, SHOCK],
        )
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = cast(&s, P0, &GRAVE_DEFILER, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    // The other two go to the bottom in the order chosen.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected an ordering, got {:?}", s.pending)
    };
    let s = resolve_stack(&choose(&s, P0, cards));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Shock"
    );
    let s = cards_16_black_use(
        &s,
        &GRAVE_DEFILER,
        "Regenerate",
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
}

#[test]
fn last_caress_drains_one_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[LAST_CARESS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &LAST_CARESS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn mournful_zombie_gives_a_player_one_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MOURNFUL_ZOMBIE])
        .mana(P0, ManaType::White, 1)
        .build();
    let targets = vec![Target::Player(P1)];
    let s = cards_16_black_use(
        &s,
        &MOURNFUL_ZOMBIE,
        "gains 1 life",
        targets,
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(resolve_stack(&s).player(P1).life, 21);
}

#[test]
fn necra_disciple_makes_mana_or_prevents_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[NECRA_DISCIPLE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let disciple = colours_on(&s, P0, &NECRA_DISCIPLE);
    let made = activate_for_mana(&s, P0, disciple, 0, Payment::from_pool(), ManaType::Red).unwrap();
    assert!(made.stack.is_empty());
    assert!(made.object(disciple).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[NECRA_DISCIPLE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let targets = vec![Target::Player(P1)];
    let s = cards_16_black_use(
        &s,
        &NECRA_DISCIPLE,
        "Prevent",
        targets.clone(),
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_stack(&s);
    let s = resolve_stack(&cast(&s, P0, &SHOCK, targets, Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn necra_sanctuary_loses_one_or_three_life() {
    let life = |permanents: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[NECRA_SANCTUARY])
            .battlefield(P0, permanents)
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .unknown_library(P0, 2)
            .build();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
                || (s.turn.number == 3 && s.turn.step == Step::PrecombatMain)
        });
        if s.pending.is_none() {
            return s.player(P1).life;
        }
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        resolve_stack(&s).player(P1).life
    };
    assert_eq!(life(&[]), 20);
    assert_eq!(life(&[GRIZZLY_BEARS]), 19);
    assert_eq!(life(&[SAVANNAH_LIONS]), 19);
    assert_eq!(life(&[GRIZZLY_BEARS, SAVANNAH_LIONS]), 17);
    // One green and white permanent is both.
    assert_eq!(life(&[WATCHWOLF]), 17);
}

#[test]
fn planar_despair_counts_basic_land_types() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL, PLAINS, ISLAND, MOUNTAIN])
        .hand(P0, &[PLANAR_DESPAIR])
        .mana(P0, ManaType::Black, 5)
        .build();
    let elemental = colours_on(&s, P1, &AIR_ELEMENTAL);
    let s = resolve_stack(&cast(&s, P0, &PLANAR_DESPAIR, vec![], Payment::from_pool()));
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(2), Some(2))
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn quagmire_druid_sacrifices_a_creature_to_destroy_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[QUAGMIRE_DRUID, GRIZZLY_BEARS])
        .battlefield(P1, &[GLORIOUS_ANTHEM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let anthem = vec![Target::Object(colours_on(&s, P1, &GLORIOUS_ANTHEM))];
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let druid =
        |payment| cards_16_black_use(&s, &QUAGMIRE_DRUID, "enchantment", anthem.clone(), payment);
    assert!(druid(Payment::from_pool()).is_err());
    let s = resolve_stack(&druid(payment).unwrap());
    assert!(s.object(bears).is_none());
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
}

#[test]
fn urborg_uprising_returns_up_to_two_creatures_and_draws() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, SCATHE_ZOMBIES, SHOCK])
        .hand(P0, &[URBORG_UPRISING])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 5)
        .build();
    let targets: Vec<Target> = [GRIZZLY_BEARS, SCATHE_ZOMBIES]
        .iter()
        .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    let two = resolve_stack(&cast(
        &s,
        P0,
        &URBORG_UPRISING,
        targets,
        Payment::from_pool(),
    ));
    assert_eq!(two.player(P0).hand.len(), 3);
    let none = resolve_stack(&cast(
        &s,
        P0,
        &URBORG_UPRISING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(none.player(P0).hand.len(), 1);
}

#[test]
fn urborg_uprising_with_its_only_target_gone_draws_nothing() {
    // Rule 608.2b: every target illegal, so the spell doesn't resolve.
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SCAVENGING_OOZE])
        .hand(P0, &[URBORG_UPRISING])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 5)
        .mana(P1, ManaType::Green, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let targets = vec![Target::Object(bears)];
    let s = cast(&s, P0, &URBORG_UPRISING, targets, Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let ooze = s.find_on_battlefield(P1, &SCAVENGING_OOZE).unwrap();
    let index = ability_index(&s, ooze, "Exile target card");
    let exile = vec![Target::Object(bears)];
    let s = activate(&s, P1, ooze, index, exile, Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.player(P0).hand.is_empty());
}

/// Rule 608.2b: with one target illegal, its colors can't be determined,
/// though it's still on the battlefield.
#[test]
fn dead_ringers_does_nothing_with_one_target_hexproof() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, ELVISH_VISIONARY])
        .hand(P0, &[DEAD_RINGERS])
        .hand(P1, &[BLOSSOMING_DEFENSE])
        .mana(P0, ManaType::Black, 5)
        .mana(P1, ManaType::Green, 1)
        .build();
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    let elf = colours_on(&s, P1, &ELVISH_VISIONARY);
    let targets = [bears, elf].map(Target::Object).to_vec();
    let s = cast(&s, P0, &DEAD_RINGERS, targets, Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let defend = vec![Target::Object(elf)];
    let s = resolve_stack(&cast(
        &s,
        P1,
        &BLOSSOMING_DEFENSE,
        defend,
        Payment::from_pool(),
    ));
    assert!(s.object(elf).is_some() && s.object(bears).is_some());
}

/// Each activation keeps the color chosen for it (603.7c).
#[test]
fn zombie_boa_activated_twice_destroys_both_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[ZOMBIE_BOA])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let boa = on_battlefield(&s, P0, &ZOMBIE_BOA);
    let i = ability_index(&s, boa, "Choose a color");
    let s = [4, 3].iter().fold(s, |s, color| {
        let s = activate(&s, P0, boa, i, vec![], Payment::from_pool()).unwrap();
        option(&resolve_top(&s), P0, *color)
    });
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[boa], P1));
    let blocks = [GRIZZLY_BEARS, HILL_GIANT]
        .map(|c| BlockDeclaration {
            blocker: on_battlefield(&s, P1, &c),
            attacker: boa,
        })
        .to_vec();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Dead before its ability resolves, it was still kicked (608.2h).
#[test]
fn desolation_angel_killed_in_response_was_still_kicked() {
    let s = Scenario::new()
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[DESOLATION_ANGEL, SWORDS_TO_PLOWSHARES])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DESOLATION_ANGEL, vec![], costs_kick(&[0])));
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let angel = vec![Target::Object(on_battlefield(&s, P0, &DESOLATION_ANGEL))];
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        angel,
        Payment::from_pool(),
    ));
    exiled(&s, &DESOLATION_ANGEL);
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
}
