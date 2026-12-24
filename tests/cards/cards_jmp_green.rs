//! Behaviour tests for the green cards whose first printing in scope is in
//! Jumpstart (JMP): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Casts the card from hand with the pool and resolves the stack (its enters
/// triggers with it) until a decision is asked for.
fn cast_all(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Allosaurus Shepherd: it and your other green spells can't be countered.
#[test]
fn allosaurus_shepherd_protects_green_spells() {
    let counter = || {
        CardDefinition::instant(OracleId::new("test-denial"), "Denial", "{0}").spell(
            vec![TargetSpec::spell()],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: None,
            },
        )
    };
    let countered = |with: &[OracleId], card: OracleId| {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, with)
                .hand(P0, std::slice::from_ref(&card))
                .card_in_hand(P0, counter()),
            P0,
        )
        .build();
        let s = cast(&s, P0, &card, vec![], Payment::from_pool());
        let spell = spell_at(&s, 0);
        let denial = s.find_in_hand_named(P0, "Denial").unwrap();
        let s = cast_from(&s, P0, denial, vec![obj(spell)], Payment::default()).unwrap();
        resolve_stack(&s).find_on_battlefield(P0, &card).is_none()
    };
    assert!(!countered(&[], ALLOSAURUS_SHEPHERD));
    assert!(countered(&[], GRIZZLY_BEARS));
    assert!(!countered(&[ALLOSAURUS_SHEPHERD], GRIZZLY_BEARS));
    assert!(countered(&[ALLOSAURUS_SHEPHERD], HILL_GIANT));
}

/// "{4}{G}{G}: Until end of turn, each Elf creature you control has base
/// power and toughness 5/5 and becomes a Dinosaur in addition to its other
/// creature types."
#[test]
fn allosaurus_shepherd_turns_elves_into_dinosaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[ALLOSAURUS_SHEPHERD, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .battlefield(P1, &[ELVISH_MYSTIC])
        .counters(P0, &LLANOWAR_ELVES, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 6)
        .build();
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let s = use_ability(&s, P0, &ALLOSAURUS_SHEPHERD, "Dinosaur", vec![]).unwrap();
    let s = resolve_top(&s);
    let shepherd = bf(&s, P0, &ALLOSAURUS_SHEPHERD);
    assert_eq!(pt(&s, shepherd), (5, 5));
    assert_eq!(pt(&s, elves), (6, 6));
    let c = s.characteristics(elves).unwrap();
    assert!(c.has_subtype("Elf") && c.has_subtype("Druid") && c.has_subtype("Dinosaur"));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &ELVISH_MYSTIC)), (1, 1));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, elves), (2, 2));
    assert!(!s.characteristics(elves).unwrap().has_subtype("Dinosaur"));
}

/// Towering Titan: a counter for each toughness among your other creatures,
/// and a defender sacrificed for trample all round.
#[test]
fn towering_titan_is_as_big_as_the_others_are_tough() {
    let s = Scenario::new()
        .hand(P0, &[TOWERING_TITAN])
        .battlefield(P0, &[SERRA_ANGEL, WALL_OF_STONE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = cast_all(&s, &TOWERING_TITAN, vec![]);
    let titan = bf(&s, P0, &TOWERING_TITAN);
    assert_eq!(pt(&s, titan), (12, 12), "4 and 8");
    let i = ability_index(&s, titan, "All creatures gain trample");
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let wall = bf(&s, P0, &WALL_OF_STONE);
    assert!(activate(&s, P0, titan, i, vec![], sacrificing(angel)).is_err());
    let s = activate(&s, P0, titan, i, vec![], sacrificing(wall)).unwrap();
    let s = resolve_top(&s);
    for id in [titan, angel, bf(&s, P1, &HILL_GIANT)] {
        assert!(s.has_keyword(id, Keyword::Trample));
    }
    assert_eq!(pt(&s, titan), (12, 12));
}

/// Neyith of the Dire Hunt: one card when any number of your creatures
/// become blocked, and one for a fight.
#[test]
fn neyith_draws_for_blocks_and_fights() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NEYITH_OF_THE_DIRE_HUNT, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let (cub, lions) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &SAVANNAH_LIONS));
    let s = to_declare_blockers(&attack(&s, P0, &[bears, giant], P1));
    let s = try_declare_blocks(&s, P1, &[(cub, bears), (lions, giant)]).unwrap();
    assert_eq!(s.stack.len(), 1, "once for both");
    assert_eq!(resolve_top(&s).player(P0).hand.len(), 1);
    let brawl = CardDefinition::sorcery(OracleId::new("test-brawl"), "Brawl", "{0}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[NEYITH_OF_THE_DIRE_HUNT, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, brawl)
        .unknown_library(P0, 5)
        .build();
    let brawl = s.find_in_hand_named(P0, "Brawl").unwrap();
    let fighters = vec![obj(bf(&s, P0, &HILL_GIANT)), obj(bf(&s, P1, &BEAR_CUB))];
    let s = resolve_stack(&cast_from(&s, P0, brawl, fighters, Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Neyith's combat ability: paid for, the target's power doubles and it must
/// be blocked this combat if able.
#[test]
fn neyith_marks_a_creature_to_be_hunted() {
    let s = Scenario::new()
        .battlefield(P0, &[NEYITH_OF_THE_DIRE_HUNT, HILL_GIANT])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = advance_until(&s, |s| s.pending.is_some());
    let asked = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    let blocks = |s: &GameState| {
        let s = to_declare_blockers(&attack(&to_declare_attackers(s), P0, &[giant], P1));
        try_declare_blocks(&s, P1, &[])
    };
    let declined = pay(&asked, P0, None);
    assert_eq!(pt(&declined, giant), (3, 3));
    assert!(blocks(&declined).is_ok());
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let paid = pay(&asked, P0, Some(Payment::tap(&forests)));
    assert_eq!(pt(&paid, giant), (6, 3));
    assert!(blocks(&paid).is_err());
}
