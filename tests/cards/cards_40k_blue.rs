//! Behaviour tests for the blue Warhammer 40,000 (40K) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const P1P1: CounterKind = CounterKind::PlusOnePlusOne;

fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    refused(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
    )
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == name && o.controller == p)
        .map(|o| o.id)
        .collect()
}

fn squad(times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Repeatable { instance: 0, times }],
        ..Payment::from_pool()
    }
}

#[test]
fn genestealer_locus_weakens_attackers_on_you_and_toughens_yours() {
    let at = |active: PlayerId| {
        let s = Scenario::new()
            .active_player(active)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GENESTEALER_LOCUS])
            .battlefield(active, &[GRIZZLY_BEARS])
            .build();
        let bear = bf(&s, active, &GRIZZLY_BEARS);
        let defender = if active == P0 { P1 } else { P0 };
        let s = resolve_stack(&attack(&s, active, &[bear], defender));
        pt(&s, bear)
    };
    assert_eq!(at(P0), (2, 3));
    assert_eq!(at(P1), (1, 2));
}

#[test]
fn genestealer_patriarch_infects_the_defending_players_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GENESTEALER_PATRIARCH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (patriarch, bear) = (
        bf(&s, P0, &GENESTEALER_PATRIARCH),
        bf(&s, P1, &GRIZZLY_BEARS),
    );
    let s = attack(&s, P0, &[patriarch], P1);
    assert!(refused_targets(&s, vec![obj(patriarch)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    let infection = CounterKind::Named("infection".into());
    assert_eq!(s.object(bear).unwrap().counter(&infection), 1);
}

/// Genestealer Patriarch: each one makes a copy, without the counters; a
/// creature without an infection counter makes none.
#[test]
fn genestealer_patriarch_copies_the_infected_dead() {
    let infection = CounterKind::Named("infection".into());
    let s = Scenario::new()
        .battlefield(P0, &[GENESTEALER_PATRIARCH, GENESTEALER_PATRIARCH])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P1, &GRIZZLY_BEARS, infection.clone(), 1)
        .counters(P1, &GRIZZLY_BEARS, P1P1, 1)
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let (bear, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = play(&s, P0, &MURDER, vec![obj(giant)]);
    assert!(s.stack.is_empty());
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(bear)]));
    let copies = named(&s, P0, "Grizzly Bears");
    assert_eq!(copies.len(), 2);
    assert_eq!(pt(&s, copies[0]), (2, 2));
    assert_eq!(s.object(copies[0]).unwrap().counter(&infection), 0);
    let bear = s.characteristics(copies[0]).unwrap();
    assert!(bear.has_subtype("Bear") && bear.has_subtype("Tyranid"));
}

#[test]
fn heralds_of_tzeentch_cascades() {
    let s = Scenario::new()
        .hand(P0, &[HERALDS_OF_TZEENTCH])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HERALDS_OF_TZEENTCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = cast_from(&s, P0, exiled(&s, &SHOCK), vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).library.len(), 2);
    let heralds = bf(&s, P0, &HERALDS_OF_TZEENTCH);
    assert!(s.has_keyword(heralds, Keyword::Flying));
}

#[test]
fn lord_of_change_draws_three_and_has_ward() {
    let s = Scenario::new()
        .hand(P0, &[LORD_OF_CHANGE])
        .hand(P1, &[MURDER])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 7)
        .mana(P1, ManaType::Black, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &LORD_OF_CHANGE, vec![]));
    assert_eq!(s.player(P0).hand.len(), 3);
    let lord = bf(&s, P0, &LORD_OF_CHANGE);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![obj(lord)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &LORD_OF_CHANGE).is_some());
}

/// Sicarian Infiltrator: each token's own enters ability draws, too.
#[test]
fn sicarian_infiltrator_draws_for_each_copy() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SICARIAN_INFILTRATOR])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast(&s, P0, &SICARIAN_INFILTRATOR, vec![], squad(2)));
    assert_eq!(named(&s, P0, "Sicarian Infiltrator").len(), 3);
    assert_eq!(s.player(P0).hand.len(), 3);
}

#[test]
fn sister_of_silence_counters_a_spell_or_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SISTER_OF_SILENCE])
        .hand(P1, &[SHOCK, GRIZZLY_BEARS])
        .battlefield(P1, &[BONE_SABRES, HILL_GIANT])
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Red, 3)
        .mana(P1, ManaType::Green, 1)
        .build();
    let flash_in = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        play(&s, P0, &SISTER_OF_SILENCE, vec![])
    };
    // An instant.
    let shock = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let g = flash_in(&shock);
    let spell = spell_at(&g, 0);
    let g = resolve_stack(&choose_targets(&g, P0, vec![obj(spell)]));
    assert_eq!(g.player(P0).life, 20);
    assert!(g.find_in_graveyard(P1, &SHOCK).is_some());
    // An activated ability.
    let (sabres, giant) = (bf(&s, P1, &BONE_SABRES), bf(&s, P1, &HILL_GIANT));
    let i = ability_index(&s, sabres, "Equip");
    let equip = activate(&s, P1, sabres, i, vec![obj(giant)], Payment::from_pool()).unwrap();
    let g = flash_in(&equip);
    let ability = g.stack[0].ability_id.expect("an ability");
    let g = resolve_stack(&choose_targets(&g, P0, vec![obj(ability)]));
    assert_eq!(g.object(sabres).unwrap().attached_to, None);
    // A creature spell can't be targeted: the ability has no target.
    let bears = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let g = flash_in(&bears);
    assert!(g.pending.is_none());
    assert_eq!(g.stack.len(), 1);
}

#[test]
fn vanguard_suppressor_draws_when_it_hits() {
    let s = Scenario::new()
        .battlefield(P0, &[VANGUARD_SUPPRESSOR])
        .unknown_library(P0, 3)
        .build();
    let s = resolve_stack(&hit_unblocked(&s, bf(&s, P0, &VANGUARD_SUPPRESSOR)));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn vanguard_suppressor_brings_a_squad() {
    let s = Scenario::new()
        .hand(P0, &[VANGUARD_SUPPRESSOR])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_stack(&cast(&s, P0, &VANGUARD_SUPPRESSOR, vec![], squad(1)));
    let two = named(&s, P0, "Vanguard Suppressor");
    assert_eq!(two.len(), 2);
    assert!(two.iter().all(|id| s.has_keyword(*id, Keyword::Flying)));
}

/// Genestealer Locus: a creature attacking a planeswalker attacks no player.
#[test]
fn genestealer_locus_ignores_attacks_on_planeswalkers() {
    for (attacker, defender) in [(P0, P1), (P1, P0)] {
        let s = Scenario::new()
            .active_player(attacker)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GENESTEALER_LOCUS])
            .battlefield(attacker, &[GRIZZLY_BEARS])
            .permanent(defender, test_jace())
            .build();
        let attacks = vec![AttackDeclaration {
            attacker: bf(&s, attacker, &GRIZZLY_BEARS),
            target: AttackTarget::Planeswalker(bf(&s, defender, &OracleId::new("test-jace"))),
        }];
        let s = act(&s, GameAction::declare_attackers(attacker, attacks).build());
        assert!(s.stack.is_empty());
    }
}

fn infect() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-infect"), "Infect", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::Named("infection".into()),
            count: Amount::Fixed(1),
        },
    )
}

/// Genestealer Patriarch's rulings: what a dead Clone was copying is what the
/// token is, not the card in the graveyard; a dead token is copied, too, the
/// Tyranid it was made included.
#[test]
fn genestealer_patriarch_copies_a_copy_and_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[GENESTEALER_PATRIARCH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CLONE, MURDER, MURDER])
        .card_in_hand(P0, infect())
        .card_in_hand(P0, infect())
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 6)
        .build();
    let clone = s.find_in_hand(P0, &CLONE).unwrap();
    let blue_only = Payment::from_pool();
    let s = resolve_top(&cast_from(&s, P0, clone, vec![], blue_only).unwrap());
    let s = choose(&s, P0, vec![bf(&s, P1, &GRIZZLY_BEARS)]);
    let copy = named(&s, P0, "Grizzly Bears");
    assert_eq!(copy.len(), 1);
    let kill = |s: &GameState, id: ObjectId| {
        let s = play(s, P0, &OracleId::new("test-infect"), vec![obj(id)]);
        resolve_stack(&play(&s, P0, &MURDER, vec![obj(id)]))
    };
    let s = kill(&s, copy[0]);
    assert!(s.find_in_graveyard(P0, &CLONE).is_some());
    let token = named(&s, P0, "Grizzly Bears");
    assert_eq!(token.len(), 1);
    let s = kill(&s, token[0]);
    let again = named(&s, P0, "Grizzly Bears");
    assert_eq!(again.len(), 1);
    assert_ne!(again, token);
    let is = s.characteristics(again[0]).unwrap();
    assert!(is.has_subtype("Bear") && is.has_subtype("Tyranid"));
}

/// Genestealer Patriarch with an infection counter copies itself as it dies
/// (rule 603.10a).
#[test]
fn genestealer_patriarch_infected_copies_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[GENESTEALER_PATRIARCH])
        .counters(
            P0,
            &GENESTEALER_PATRIARCH,
            CounterKind::Named("infection".into()),
            1,
        )
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let patriarch = bf(&s, P0, &GENESTEALER_PATRIARCH);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(patriarch)]));
    let copy = named(&s, P0, "Genestealer Patriarch");
    assert_eq!(copy.len(), 1);
    assert_eq!(s.abilities_of(copy[0]).len(), 2);
}

/// Heralds of Tzeentch: the cards are exiled whether or not the last is cast.
#[test]
fn heralds_of_tzeentch_may_decline() {
    let s = Scenario::new()
        .hand(P0, &[HERALDS_OF_TZEENTCH])
        .library(P0, &[LORD_OF_CHANGE, SHOCK, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast(&s, P0, &HERALDS_OF_TZEENTCH, vec![], Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 0);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(
        s.object(library[0]).unwrap().card.name,
        "Island",
        "the rest go to the bottom"
    );
    assert!(exiled_owned_by(&s, P0).is_empty());
}

#[test]
fn sister_of_silence_counters_a_triggered_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SISTER_OF_SILENCE])
        .hand(P1, &[LORD_OF_CHANGE])
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Blue, 7)
        .build();
    let s = play(&s, P1, &LORD_OF_CHANGE, vec![]);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SISTER_OF_SILENCE, vec![]);
    let draw = s.stack[0].ability_id.expect("an ability");
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(draw)]));
    assert_eq!(s.player(P1).hand.len(), 0);
}
