//! Behaviour tests for the colorless Reality Fracture Commander (FRC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Darksteel Angel: "Flying, indestructible"; "You can't lose the game and
/// your opponents can't win the game"; "Creatures you control can't have
/// -1/-1 counters put on them."
#[test]
fn darksteel_angel_keeps_you_in_the_game_and_your_creatures_whole() {
    let s = plenty(Scenario::new(), P0)
        .life(P0, 3)
        .hand(P0, &[LIGHTNING_BOLT, PUNCTURE_BLAST, PUNCTURE_BLAST])
        .battlefield(P0, &[DARKSTEEL_ANGEL, SERRA_ANGEL])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let hit = |card: &OracleId, target: Target| {
        resolve_top(&cast(&s, P0, card, vec![target], Payment::from_pool()))
    };
    let dead = hit(&LIGHTNING_BOLT, Target::Player(P0));
    assert_eq!(dead.player(P0).life, 0);
    assert!(!dead.is_finished());
    let yours = bf(&s, P0, &SERRA_ANGEL);
    let theirs = bf(&s, P1, &AIR_ELEMENTAL);
    assert_eq!(
        pt(&hit(&PUNCTURE_BLAST, Target::Object(yours)), yours),
        (4, 4)
    );
    let hurt = hit(&PUNCTURE_BLAST, Target::Object(theirs));
    assert_eq!(pt(&hurt, theirs), (1, 1));
}

/// Memnarch, the Warden: "When Memnarch enters, create two 1/1 colorless Myr
/// artifact creature tokens"; "Whenever Memnarch attacks, draw a card for
/// each artifact you control."
#[test]
fn memnarch_makes_myr_and_draws_for_artifacts() {
    let (s, _) = cast_creature(&MEMNARCH_THE_WARDEN, "{10}");
    let tokens: Vec<_> = s.permanents().filter(|o| o.card.is_token).collect();
    assert_eq!(tokens.len(), 2);
    assert_eq!(pt(&s, tokens[0].id), (1, 1));
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MEMNARCH_THE_WARDEN, MEMNITE, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .unknown_library(P0, 5)
        .build();
    let memnarch = bf(&s, P0, &MEMNARCH_THE_WARDEN);
    let s = resolve_top(&attack(&s, P0, &[memnarch], P1));
    assert_eq!(s.player(P0).hand.len(), 2, "itself and Memnite");
}

/// Omnath, Locus of the Void: "Omnath gets +1/+1 for each unspent mana you
/// have"; "If you would lose unspent mana, that mana becomes colorless
/// instead"; "Whenever a land you control enters, add {C}{C}."
#[test]
fn omnath_keeps_and_grows_with_your_mana() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[OMNATH_LOCUS_OF_THE_VOID])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let omnath = bf(&s, P0, &OMNATH_LOCUS_OF_THE_VOID);
    assert_eq!(pt(&s, omnath), (8, 8), "only yours");
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 1, "it uses the stack");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, omnath), (10, 10));
    let s = advance_until(&s, |s| s.turn.step != Step::PrecombatMain);
    assert_eq!(s.player(P0).mana_pool.total(), 4);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 4);
    assert_eq!(s.player(P1).mana_pool.total(), 0);
}

fn gingerbrutes(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == "Gingerbrute")
        .map(|o| o.id)
        .collect()
}

/// Ginger, Queen of Sweets: its controller becomes the monarch, and at each
/// upkeep, theirs or not, the monarch who controls it gets a Gingerbrute,
/// mana cost and all; not once another player is the monarch.
#[test]
fn ginger_bakes_for_the_monarch() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GINGER_QUEEN_OF_SWEETS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_stack(&play(&s, P0, &GINGER_QUEEN_OF_SWEETS, vec![]));
    assert_eq!(s.monarch, Some(P0));
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 2 && !s.stack.is_empty()
    }));
    let [brute] = gingerbrutes(&s)[..] else {
        panic!("{:?}", gingerbrutes(&s))
    };
    let o = s.object(brute).unwrap();
    assert_eq!(o.controller, P0);
    assert_eq!(o.card.mana_value(), 1);
    assert_eq!(pt(&s, brute), (1, 1));
    assert!(s.has_keyword(brute, Keyword::Haste));
    let c = s.characteristics(brute).unwrap();
    assert!(c.has_subtype("Food") && c.has_subtype("Golem"));
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    assert_eq!(gingerbrutes(&s).len(), 2);
    let mut lost = s;
    lost.monarch = Some(P1);
    let lost = advance_until(&lost, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(gingerbrutes(&lost).len(), 2);
}

/// A Gingerbrute token's abilities: evasion for {1}, 3 life for {2}, {T} and
/// the token; Ginger herself is worth 6.
#[test]
fn ginger_and_her_gingerbrutes_are_food() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GINGER_QUEEN_OF_SWEETS])
        .monarch(P0);
    let s = resolve_top(&at_upkeep_of(s, P0));
    let brute = gingerbrutes(&s)[0];
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let used = |text: &str| {
        let i = ability_index(&s, brute, text);
        resolve_top(&activate(&s, P0, brute, i, vec![], Payment::from_pool()).unwrap())
    };
    assert_eq!(used("You gain 3").player(P0).life, 23);
    assert!(gingerbrutes(&used("You gain 3")).is_empty());
    assert!(!used("except by creatures").stack.iter().any(|_| true));
    let s =
        resolve_top(&use_ability(&s, P0, &GINGER_QUEEN_OF_SWEETS, "You gain 6", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 26);
    assert!(s.find_in_graveyard(P0, &GINGER_QUEEN_OF_SWEETS).is_some());
}
