//! Behaviour tests for the white Warhammer 40,000 (40K) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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
fn and_they_shall_know_no_fear_helps_your_creatures_of_the_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[AND_THEY_SHALL_KNOW_NO_FEAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = name(
        &play(&s, P0, &AND_THEY_SHALL_KNOW_NO_FEAR, vec![]),
        P0,
        "Bear",
    );
    for (id, power, helped) in [
        (bf(&s, P0, &GRIZZLY_BEARS), 3, true),
        (bf(&s, P0, &HILL_GIANT), 3, false),
        (bf(&s, P1, &GRIZZLY_BEARS), 2, false),
    ] {
        assert_eq!(s.power(id), Some(power));
        assert_eq!(s.has_keyword(id, Keyword::Indestructible), helped);
    }
}

fn celestine(gained: i32) -> GameState {
    let heal = CardDefinition::sorcery(OracleId::new("test-heal"), "Heal", "{0}")
        .spell(vec![], Effect::gain_life(gained));
    let s = Scenario::new()
        .battlefield(P0, &[CELESTINE_THE_LIVING_SAINT])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER, SHOCK])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, heal)
        .build();
    let s = play(&s, P0, &OracleId::new("test-heal"), vec![]);
    advance_until(&s, |s| s.pending.is_some() && s.turn.step == Step::End)
}

#[test]
fn celestine_returns_a_creature_no_larger_than_the_life_gained() {
    let s = celestine(2);
    let card = |c: &OracleId| obj(s.find_in_graveyard(P0, c).unwrap());
    assert!(refused_targets(&s, vec![card(&HILL_GIANT)]));
    assert!(refused_targets(&s, vec![card(&SHOCK)]));
    assert!(refused_targets(
        &s,
        vec![obj(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap())]
    ));
    assert!(refused_targets(&s, vec![]), "not up to one");
    let g = resolve_top(&choose_targets(&s, P0, vec![card(&GRIZZLY_BEARS)]));
    assert!(g.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Celestine has no "if you gained life": X can be 0.
#[test]
fn celestine_returns_a_free_creature_without_life_gained() {
    let s = celestine(0);
    let card = |c: &OracleId| obj(s.find_in_graveyard(P0, c).unwrap());
    assert!(refused_targets(&s, vec![card(&GRIZZLY_BEARS)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![card(&ORNITHOPTER)]));
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

#[test]
fn defenders_of_humanity_enters_with_x_warriors() {
    let s = Scenario::new()
        .hand(P0, &[DEFENDERS_OF_HUMANITY])
        .mana(P0, ManaType::White, 10)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DEFENDERS_OF_HUMANITY,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let source = bf(&s, P0, &DEFENDERS_OF_HUMANITY);
    let i = ability_index(&s, source, "Exile this enchantment");
    // In response, with no creatures yet: the two X's are separate.
    let s2 = activate_x(&s, P0, source, i, vec![], Payment::from_pool(), 1).unwrap();
    assert_eq!(exiled_owned_by(&s2, P0).len(), 1);
    let s2 = resolve_top(&s2);
    assert_eq!(named(&s2, P0, "Astartes Warrior Token").len(), 1);
    let s2 = resolve_top(&s2);
    assert_eq!(named(&s2, P0, "Astartes Warrior Token").len(), 3);

    let s = resolve_top(&s);
    let warriors = named(&s, P0, "Astartes Warrior Token");
    assert_eq!(warriors.len(), 2);
    assert_eq!(pt(&s, warriors[0]), (2, 2));
    assert!(s.has_keyword(warriors[0], Keyword::Vigilance));
    assert!(activate_x(&s, P0, source, i, vec![], Payment::from_pool(), 1).is_err());
}

#[test]
fn defenders_of_humanity_only_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DEFENDERS_OF_HUMANITY])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let source = bf(&s, P0, &DEFENDERS_OF_HUMANITY);
    let i = ability_index(&s, source, "Exile this enchantment");
    assert!(activate_x(&s, P0, source, i, vec![], Payment::from_pool(), 1).is_err());
}

#[test]
fn for_the_emperor_pumps_your_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FOR_THE_EMPEROR])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = play(&s, P0, &FOR_THE_EMPEROR, vec![]);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bear), (4, 4));
    assert!(s.has_keyword(bear, Keyword::Vigilance) && s.has_keyword(bear, Keyword::Lifelink));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

#[test]
fn grey_knight_paragon_destroys_an_attacker_or_exiles_a_demon() {
    let demon = CardDefinition::creature(
        OracleId::new("test-demon"),
        "Demon",
        "{2}{B}",
        &["Demon"],
        3,
        3,
    );
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(P1, demon)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GREY_KNIGHT_PARAGON])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let demon = bf(&s, P1, &OracleId::new("test-demon"));
    // The pool empties as steps end: this one hasn't.
    let s = attack(&s, P1, &[bear, demon], P0);
    let s = play(
        &act(&s, GameAction::pass(P1)),
        P0,
        &GREY_KNIGHT_PARAGON,
        vec![],
    );
    assert!(
        refused_targets(&s, vec![obj(bf(&s, P1, &HILL_GIANT))]),
        "not attacking"
    );
    let g = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(g.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let g = resolve_top(&choose_targets(&s, P0, vec![obj(demon)]));
    assert!(
        g.find_in_graveyard(P1, &OracleId::new("test-demon"))
            .is_none()
    );
    assert_eq!(exiled_owned_by(&g, P1).len(), 1);
}

#[test]
fn space_marine_devastator_and_its_squad_each_destroy_something() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, GRIZZLY_BEARS])
        .hand(P0, &[SPACE_MARINE_DEVASTATOR])
        .mana(P0, ManaType::White, 6)
        .build();
    let (ring, thopter) = (bf(&s, P1, &SOL_RING), bf(&s, P1, &ORNITHOPTER));
    let mut s = resolve_top(&cast(&s, P0, &SPACE_MARINE_DEVASTATOR, vec![], squad(1)));
    assert!(refused_targets(&s, vec![obj(bf(&s, P1, &GRIZZLY_BEARS))]));
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(
        none.find_on_battlefield(P1, &SOL_RING).is_some(),
        "up to one"
    );
    for target in [ring, thopter] {
        s = resolve_stack(&choose_targets(&s, P0, vec![obj(target)]));
    }
    assert_eq!(named(&s, P0, "Space Marine Devastator").len(), 2);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
}

#[test]
fn space_marine_scout_finds_a_plains_when_behind_on_lands() {
    let at = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[FOREST])
            .battlefield(P1, theirs)
            .hand(P0, &[SPACE_MARINE_SCOUT])
            .library(P0, &[PLAINS, FOREST])
            .mana(P0, ManaType::White, 3)
            .build();
        play(&s, P0, &SPACE_MARINE_SCOUT, vec![])
    };
    assert!(at(&[FOREST]).stack.is_empty(), "as many isn't more");
    let s = resolve_top(&at(&[FOREST, FOREST]));
    let no = option(&s, P0, 0);
    assert!(no.pending.is_none() && no.find_on_battlefield(P0, &PLAINS).is_none());
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(refused(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![forest]
        }
    ));
    let s = choose(&s, P0, vec![find_in_library(&s, P0, &PLAINS).unwrap()]);
    assert!(s.object(bf(&s, P0, &PLAINS)).unwrap().tapped);
}

#[test]
fn thunderwolf_cavalry_puts_counters_on_your_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERWOLF_CAVALRY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let wolf = bf(&s, P0, &THUNDERWOLF_CAVALRY);
    let s = resolve_stack(&hit_unblocked(&s, wolf));
    assert_eq!(pt(&s, wolf), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

/// Triumph of Saint Katherine dies with this library; its trigger is on the
/// stack.
fn triumph_dies(library: &[OracleId]) -> GameState {
    let exile = CardDefinition::instant(OracleId::new("test-exile"), "Exile", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[TRIUMPH_OF_SAINT_KATHERINE])
        .library(P0, library)
        .hand(P0, &[MURDER])
        .card_in_hand(P0, exile)
        .mana(P0, ManaType::Black, 3)
        .build();
    let triumph = bf(&s, P0, &TRIUMPH_OF_SAINT_KATHERINE);
    let s = play(&s, P0, &MURDER, vec![obj(triumph)]);
    assert_eq!(s.stack.len(), 1);
    s
}

#[test]
fn triumph_of_saint_katherine_goes_back_among_the_top_seven() {
    let library = [
        FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, ISLAND, SWAMP,
    ];
    let s = resolve_top(&triumph_dies(&library));
    assert!(s.pending.is_none(), "nobody orders them: {:?}", s.pending);
    let cards: Vec<ObjectId> = s.player(P0).library.to_vec();
    let names: Vec<&str> = cards
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.as_str())
        .collect();
    assert_eq!(names.len(), 9);
    assert!(names[..7].contains(&"Triumph of Saint Katherine"));
    assert_eq!(names[7..], ["Island", "Swamp"]);
    assert!(exiled_owned_by(&s, P0).is_empty());
    for p in [P0, P1] {
        for id in &cards {
            assert!(
                !s.object(*id).unwrap().known_to.contains(&p),
                "a shuffled pile"
            );
        }
    }
}

/// The rulings: fewer than six cards in the library, or the card gone from
/// the graveyard, and nothing is exiled.
#[test]
fn triumph_of_saint_katherine_does_nothing_without_all_seven_cards() {
    let s = resolve_top(&triumph_dies(&[FOREST; 5]));
    assert!(
        s.find_in_graveyard(P0, &TRIUMPH_OF_SAINT_KATHERINE)
            .is_some()
    );
    assert_eq!(s.player(P0).library.len(), 5);

    let s = triumph_dies(&[FOREST; 7]);
    let card = s
        .find_in_graveyard(P0, &TRIUMPH_OF_SAINT_KATHERINE)
        .unwrap();
    let s = play(&s, P0, &OracleId::new("test-exile"), vec![obj(card)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).library.len(), 7);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Triumph of Saint Katherine under an opponent's control goes to its
/// owner's graveyard, not "your" graveyard.
#[test]
fn triumph_of_saint_katherine_stolen_does_not_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIUMPH_OF_SAINT_KATHERINE])
        .attached(P1, &CONTROL_MAGIC, P0, &TRIUMPH_OF_SAINT_KATHERINE)
        .library(P0, &[FOREST; 7])
        .library(P1, &[FOREST; 7])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let triumph = bf(&s, P1, &TRIUMPH_OF_SAINT_KATHERINE);
    let s = play(&s, P0, &MURDER, vec![obj(triumph)]);
    assert!(
        s.find_in_graveyard(P0, &TRIUMPH_OF_SAINT_KATHERINE)
            .is_some()
    );
    assert!(s.stack.is_empty());
}

#[test]
fn ultramarines_honour_guard_and_its_squad_pump_each_other() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ULTRAMARINES_HONOUR_GUARD])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_stack(&cast(&s, P0, &ULTRAMARINES_HONOUR_GUARD, vec![], squad(1)));
    let guards = named(&s, P0, "Ultramarines Honour Guard");
    assert_eq!(guards.len(), 2);
    assert!(guards.iter().all(|id| pt(&s, *id) == (3, 3)));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
}

/// Vexilus Praetor: rule 903.3: no permanent here is a commander, so none
/// has the protection, itself included.
#[test]
fn vexilus_praetor_protects_only_commanders() {
    let s = Scenario::new()
        .battlefield(P0, &[VEXILUS_PRAETOR, GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    for card in [&VEXILUS_PRAETOR, &GRIZZLY_BEARS] {
        assert!(
            try_cast(
                &s,
                P0,
                &GIANT_GROWTH,
                vec![obj(bf(&s, P0, card))],
                Payment::from_pool()
            )
            .is_ok()
        );
    }
}

/// Zephyrim cast for its miracle cost as it's drawn, with its squad cost
/// paid, too (the ruling).
#[test]
fn zephyrim_brings_a_squad_with_miracle() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, &[ZEPHYRIM, FOREST])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(matches!(s.pending, Some(Decision::Miracle { .. })));
    let s = resolve_top(&option(&s, P0, 1));
    let card = s.find_in_hand(P0, &ZEPHYRIM).unwrap();
    let payment = |times| Payment {
        alternative: Some(AlternativeCost::Miracle),
        additional: vec![AdditionalCost::Repeatable { instance: 0, times }],
        ..Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS))
    };
    assert!(cast_from(&s, P0, card, vec![], payment(2)).is_err());
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], payment(1)).unwrap());
    let two = named(&s, P0, "Zephyrim");
    assert_eq!(two.len(), 2);
    for id in two {
        assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Vigilance));
    }
}

#[test]
fn and_they_shall_know_no_fear_names_a_creature_type() {
    let s = Scenario::new()
        .hand(P0, &[AND_THEY_SHALL_KNOW_NO_FEAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = play(&s, P0, &AND_THEY_SHALL_KNOW_NO_FEAR, vec![]);
    for (word, allowed) in [
        ("Vehicle", false),
        ("Vampire Knight", false),
        ("Artifact", false),
        ("Knight", true),
    ] {
        let named = GameAction::ChooseName {
            player: P0,
            name: word.into(),
        };
        assert_eq!(!refused(&s, named), allowed, "{word}");
    }
}

#[test]
fn grey_knight_paragon_without_an_attacker_has_no_target() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GREY_KNIGHT_PARAGON])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = play(&s, P0, &GREY_KNIGHT_PARAGON, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Space Marine Scout's ruling: the "if" is checked again as the ability
/// resolves.
#[test]
fn space_marine_scout_checks_the_lands_again() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[STRIP_MINE, FOREST])
        .hand(P0, &[SPACE_MARINE_SCOUT])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P0, &SPACE_MARINE_SCOUT, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let mine = bf(&s, P1, &STRIP_MINE);
    let i = ability_index(&s, mine, "Destroy");
    let target = vec![obj(bf(&s, P1, &FOREST))];
    let s = activate(&s, P1, mine, i, target, Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &PLAINS).is_none());
}

/// Triumph of Saint Katherine as a token: it isn't in the graveyard as the
/// ability resolves, so nothing is exiled.
#[test]
fn triumph_of_saint_katherine_token_exiles_nothing() {
    let copy = CardDefinition::sorcery(OracleId::new("test-copy"), "Copy", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            attached_to: None,
            tapped: false,
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions::default(),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[TRIUMPH_OF_SAINT_KATHERINE])
        .library(P0, &[FOREST; 7])
        .card_in_hand(P0, copy)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = bf(&s, P0, &TRIUMPH_OF_SAINT_KATHERINE);
    let s = play(&s, P0, &OracleId::new("test-copy"), vec![obj(card)]);
    let token = named(&s, P0, "Triumph of Saint Katherine")
        .into_iter()
        .find(|id| *id != card)
        .unwrap();
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(token)]));
    assert_eq!(s.player(P0).library.len(), 7);
    assert!(exiled_owned_by(&s, P0).is_empty());
}

/// Triumph of Saint Katherine: with exactly six cards all are in the pile;
/// drawn first in a turn, it's cast for {1}{W}.
#[test]
fn triumph_of_saint_katherine_has_miracle() {
    let s = resolve_top(&triumph_dies(&[FOREST; 6]));
    assert_eq!(s.player(P0).library.len(), 7);

    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[PLAINS, PLAINS])
        .library(P0, &[TRIUMPH_OF_SAINT_KATHERINE, FOREST])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(matches!(s.pending, Some(Decision::Miracle { .. })));
    let s = resolve_top(&option(&s, P0, 1));
    let card = s.find_in_hand(P0, &TRIUMPH_OF_SAINT_KATHERINE).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS))
    };
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], payment).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &TRIUMPH_OF_SAINT_KATHERINE)), (5, 5));
}

/// Vexilus Praetor if every permanent were a commander: yours can't be
/// targeted, blocked or damaged; an opponent's have nothing.
#[test]
fn vexilus_praetor_protects_your_commanders_from_everything() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, with_commanders(&VEXILUS_PRAETOR))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let (praetor, bear) = (bf(&s, P0, &VEXILUS_PRAETOR), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[praetor, bear], P1);
    let grow = |id| try_cast(&s, P0, &GIANT_GROWTH, vec![obj(id)], Payment::from_pool());
    assert!(grow(praetor).is_err() && grow(bear).is_err());
    assert!(grow(giant).is_ok());
    let s = to_declare_blockers(&s);
    for attacker in [praetor, bear] {
        assert!(try_declare_blocks(&s, P1, &[(giant, attacker)]).is_err());
    }
}
