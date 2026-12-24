//! Commander 2017 (C17): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn creature(name: &str, types: &[&str]) -> CardDefinition {
    let id = OracleId::new(format!("test-{name}"));
    CardDefinition::creature(id, name, "{0}", types, 1, 1)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} isn't on {player:?}'s battlefield"))
}

fn hand(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

/// Curse of Verbosity: you draw when the enchanted opponent is attacked; on
/// yourself, the attacking opponent draws too.
#[test]
fn curse_of_verbosity_draws_for_the_attackers() {
    for (enchanted, attacker, drawn) in [(P1, P0, (1, 0)), (P0, P1, (1, 1))] {
        let s = Scenario::new()
            .hand(P0, &[CURSE_OF_VERBOSITY])
            .mana(P0, ManaType::Blue, 3)
            .permanent(attacker, creature("Ox", &["Ox"]))
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = play(&s, P0, &CURSE_OF_VERBOSITY, vec![Target::Player(enchanted)]);
        let s = advance_until(&s, |s| {
            s.pending == Some(Decision::DeclareAttackers { player: attacker })
        });
        let before = (hand(&s, P0), hand(&s, P1));
        let s = resolve_top(&attack(
            &s,
            attacker,
            &[named(&s, attacker, "Ox")],
            enchanted,
        ));
        let after = (hand(&s, P0), hand(&s, P1));
        assert_eq!((after.0 - before.0, after.1 - before.1), drawn);
    }
}

/// Galecaster Colossus: any untapped Wizard of yours pays, one that just
/// came under your control too (itself included); it returns a nonland
/// permanent you don't control.
#[test]
fn galecaster_colossus_taps_wizards() {
    let s = Scenario::new()
        .hand(P0, &[GALECASTER_COLOSSUS])
        .mana(P0, ManaType::Blue, 7)
        .permanent(P0, creature("Sage", &["Wizard"]))
        .permanent(P0, creature("Ox", &["Ox"]))
        .permanent(P1, creature("Elk", &["Elk"]))
        .permanent(P1, creature("Yak", &["Ox"]))
        .battlefield(P1, &[FOREST])
        .build();
    let s = play(&s, P0, &GALECASTER_COLOSSUS, vec![]);
    let colossus = bf(&s, P0, &GALECASTER_COLOSSUS);
    let i = ability_index(&s, colossus, "Tap an untapped Wizard");
    let bounce = |s: &GameState, wizard, target| {
        let target = vec![Target::Object(target)];
        activate(s, P0, colossus, i, target, tapping(&[wizard]))
    };
    let (sage, ox) = (named(&s, P0, "Sage"), named(&s, P0, "Ox"));
    let (elk, yak) = (named(&s, P1, "Elk"), named(&s, P1, "Yak"));
    assert!(bounce(&s, ox, elk).is_err(), "not a Wizard");
    assert!(bounce(&s, sage, ox).is_err(), "you control it");
    assert!(bounce(&s, sage, bf(&s, P1, &FOREST)).is_err(), "a land");
    let s = resolve_top(&bounce(&s, colossus, elk).unwrap());
    assert!(s.object(colossus).unwrap().tapped);
    assert!(s.find_in_hand_named(P1, "Elk").is_some());
    assert!(bounce(&s, colossus, yak).is_err(), "tapped");
    let s = resolve_top(&bounce(&s, sage, yak).unwrap());
    assert!(s.find_in_hand_named(P1, "Yak").is_some());
}

/// Kindred Discovery: a card for each creature you control of the chosen
/// type that enters, and for each that attacks.
#[test]
fn kindred_discovery_draws_as_the_type_enters_and_attacks() {
    let s = Scenario::new()
        .hand(P0, &[KINDRED_DISCOVERY])
        .mana(P0, ManaType::Blue, 5)
        .permanent(P0, creature("Elk", &["Elk"]))
        .permanent(P0, creature("Moose", &["Elk"]))
        .permanent(P0, creature("Ox", &["Ox"]))
        .card_in_hand(P0, creature("Hart", &["Elk"]))
        .card_in_hand(P0, creature("Yak", &["Ox"]))
        .unknown_library(P0, 10)
        .build();
    let s = name(&play(&s, P0, &KINDRED_DISCOVERY, vec![]), P0, "Elk");
    let enter = |s: &GameState, card: &str| {
        let id = s.find_in_hand_named(P0, card).unwrap();
        resolve_top(&cast_from(s, P0, id, vec![], Payment::default()).unwrap())
    };
    let s = enter(&s, "Yak");
    assert!(s.stack.is_empty(), "another type");
    let s = enter(&s, "Hart");
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(hand(&s, P0), 1);
    let attackers = ["Elk", "Moose", "Ox"].map(|n| named(&s, P0, n));
    let s = attack(&at_declare_attackers(&s), P0, &attackers, P1);
    assert_eq!(s.stack.len(), 2, "one for each");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(hand(&s, P0), 3);
}

/// A position with Magus of the Mind and six cards in the library, whose
/// ability has resolved after `casts` free spells of either player.
fn magus_after(casts: usize) -> GameState {
    let free = |i: usize| {
        let id = OracleId::new(format!("test-rite-{i}"));
        CardDefinition::instant(id, &format!("Rite {i}"), "{0}").spell(vec![], Effect::gain_life(1))
    };
    let mut scenario = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_MIND])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                FOREST,
                GRIZZLY_BEARS,
                FOREST,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Blue, 1);
    for i in 0..casts {
        scenario = scenario.card_in_hand(if i == 0 { P1 } else { P0 }, free(i));
    }
    let mut s = scenario.build();
    let magus = bf(&s, P0, &MAGUS_OF_THE_MIND);
    let i = ability_index(&s, magus, "Shuffle your library");
    s = activate(&s, P0, magus, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield(P0, &MAGUS_OF_THE_MIND).is_none());
    for i in 0..casts {
        let who = if i == 0 { P1 } else { P0 };
        if s.priority != Some(who) {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        }
        let id = s.find_in_hand_named(who, &format!("Rite {i}")).unwrap();
        s = resolve_top(&cast_from(&s, who, id, vec![], Payment::default()).unwrap());
    }
    resolve_top(&s)
}

/// Magus of the Mind: X is one plus the spells cast this turn, by any
/// player, as the ability resolves.
#[test]
fn magus_of_the_mind_counts_every_spell() {
    for casts in 0..3 {
        let s = magus_after(casts);
        assert_eq!(exiled_owned_by(&s, P0).len(), casts + 1);
        assert_eq!(s.player(P0).library.len(), 5 - casts);
    }
}

/// Magus of the Mind: the exiled cards are played this turn, the land as
/// your land play, the spells for free; not next turn.
#[test]
fn magus_of_the_mind_plays_what_it_exiled() {
    // Four of the six cards, whatever the shuffle: a land and a creature.
    let s = magus_after(3);
    let of = |s: &GameState, card: &OracleId| {
        exiled_owned_by(s, P0)
            .into_iter()
            .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
    };
    let (land, bears) = (of(&s, &FOREST).unwrap(), of(&s, &GRIZZLY_BEARS).unwrap());
    let play_it = |s: &GameState| {
        let action = GameAction::play_land(P0, land).build();
        apply(s, action, &ApplyFlags::NONE)
    };
    let played = play_it(&s).unwrap();
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    let cast = resolve_top(&cast_from(&played, P0, bears, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = Scenario::new().unknown_library(P1, 3).add_to(&s);
    let later = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    assert!(play_it(&later).is_err());
    assert!(cast_from(&later, P0, bears, vec![], free()).is_err());
}
