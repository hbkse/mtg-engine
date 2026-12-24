//! Creature-type text changes (rules 612.1, 612.2a): Artificial Evolution.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn evolve(s: &GameState, target: ObjectId, from: &str, to: &str) -> GameState {
    let s = cast(
        s,
        P0,
        &ARTIFICIAL_EVOLUTION,
        vec![Target::Object(target)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = name(&s, P0, from);
    name(&s, P0, to)
}

#[test]
fn a_lord_changed_to_another_creature_type() {
    // Arahbo's "other Cats you control get +1/+1" becomes "other Bears";
    // its own type line Cat becomes Bear too.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[ARAHBO_THE_FIRST_FANG, BEAR_CUB])
        .hand(P0, &[ARTIFICIAL_EVOLUTION])
        .build();
    let arahbo = s.find_on_battlefield(P0, &ARAHBO_THE_FIRST_FANG).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(2));
    let s = evolve(&s, arahbo, "Cat", "Bear");
    assert_eq!(s.power(bear), Some(3));
    let types = s.characteristics(arahbo).unwrap().subtypes;
    assert!(types.contains(&"Bear".to_string()) && !types.contains(&"Cat".to_string()));
}

#[test]
fn the_new_type_cant_be_wall() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[ARAHBO_THE_FIRST_FANG])
        .hand(P0, &[ARTIFICIAL_EVOLUTION])
        .build();
    let arahbo = s.find_on_battlefield(P0, &ARAHBO_THE_FIRST_FANG).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARTIFICIAL_EVOLUTION,
        vec![Target::Object(arahbo)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Cat");
    let wall = apply(
        &s,
        GameAction::ChooseName {
            player: P0,
            name: "Wall".into(),
        },
        &ApplyFlags::NONE,
    );
    assert!(wall.is_err());
}

/// Rule 612.1: "one creature type with another": the type being replaced
/// isn't offered as the new one, and is refused.
#[test]
fn the_new_type_is_another_one() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[ARAHBO_THE_FIRST_FANG])
        .hand(P0, &[ARTIFICIAL_EVOLUTION])
        .build();
    let arahbo = s.find_on_battlefield(P0, &ARAHBO_THE_FIRST_FANG).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARTIFICIAL_EVOLUTION,
        vec![Target::Object(arahbo)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Cat");
    let cat = GameAction::ChooseName {
        player: P0,
        name: "Cat".into(),
    };
    let asked = mtg_engine_core::queries::request(&s).unwrap().asked;
    assert!(!asked.allows(&cat));
    assert!(apply(&s, cat, &ApplyFlags::NONE).is_err());
}

#[test]
fn a_token_named_by_its_creature_type_is_renamed() {
    // Rule 612.2a: Release the Dogs on the stack is changed Dog -> Elf: its
    // tokens are Elf creature tokens named Elf Token.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[RELEASE_THE_DOGS, ARTIFICIAL_EVOLUTION])
        .build();
    let s = cast(&s, P0, &RELEASE_THE_DOGS, vec![], Payment::from_pool());
    let spell = match s.stack[0].source {
        mtg_engine::stack::StackSource::Spell(id) => id,
        _ => unreachable!(),
    };
    let s = evolve(&s, spell, "Dog", "Elf");
    let s = resolve_top(&s);
    let elves: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.card.name == "Elf Token")
        .collect();
    assert_eq!(elves.len(), 4);
    assert!(elves[0].card.subtypes.contains(&"Elf".to_string()));
}

/// Rules 612.2a / 111.4: of a token with two types, the changed one changes
/// in its name too; a name the effect gives it (612.2) doesn't.
#[test]
fn a_token_of_two_types_is_renamed_and_a_named_one_isnt() {
    let made = CardDefinition::creature_token("Dog Soldier", &[], &["Dog", "Soldier"], 1, 1);
    let named = CardDefinition::creature_token("Dog", &[], &["Dog", "Scout"], 1, 1);
    let call = CardDefinition::instant(OracleId::new("test-call"), "Test Call", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(made, 1),
            Effect::create_tokens(named, 1),
        ]),
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[ARTIFICIAL_EVOLUTION])
        .card_in_hand(P0, call)
        .build();
    let id = s.find_in_hand_named(P0, "Test Call").unwrap();
    let s = act(&s, GameAction::cast(P0, id).build());
    let spell = match s.stack[0].source {
        mtg_engine::stack::StackSource::Spell(id) => id,
        _ => unreachable!(),
    };
    let s = resolve_top(&evolve(&s, spell, "Dog", "Elf"));
    let names: Vec<&str> = s.permanents().map(|o| o.card.name.as_str()).collect();
    assert_eq!(names, ["Elf Soldier Token", "Dog"]);
}

/// Rules 612.1 / 612.2a: "by replacing all instances of one creature type
/// with Vampire": only the type replaced is chosen, any creature type, one
/// the text doesn't have (which changes nothing) or Vampire included.
#[test]
fn a_creature_type_replaced_with_the_one_the_effect_says() {
    let blood = CardDefinition::instant(OracleId::new("test-blood"), "Test Blood", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::change_creature_type_text_to(Objects::Target(0), "Vampire"),
    );
    let s = Scenario::new()
        .battlefield(P0, &[ARAHBO_THE_FIRST_FANG, BEAR_CUB])
        .card_in_hand(P0, blood)
        .build();
    let arahbo = s.find_on_battlefield(P0, &ARAHBO_THE_FIRST_FANG).unwrap();
    let id = s.find_in_hand_named(P0, "Test Blood").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, id, vec![Target::Object(arahbo)], Payment::default()).unwrap(),
    );
    assert_eq!(
        mtg_engine_core::queries::pending_description(&s)
            .unwrap()
            .text,
        "Choose the creature type to replace with Vampire"
    );
    let types = |s: &GameState| s.characteristics(arahbo).unwrap().subtypes;
    let before = types(&s);
    let changed = name(&s, P0, "Cat");
    assert!(changed.pending.is_none(), "the new type isn't asked");
    assert!(types(&changed).contains(&"Vampire".to_string()));
    assert!(!types(&changed).contains(&"Cat".to_string()));
    assert_eq!(types(&name(&s, P0, "Bear")), before);
    assert_eq!(types(&name(&s, P0, "Vampire")), before);
    let artifact = GameAction::ChooseName {
        player: P0,
        name: "Artifact".into(),
    };
    assert!(apply(&s, artifact, &ApplyFlags::NONE).is_err());
}
