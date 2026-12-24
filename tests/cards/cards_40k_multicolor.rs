//! Behaviour tests for the multicolored Warhammer 40,000 Commander (40K)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Inquisitor Eisenhorn: "Whenever Inquisitor Eisenhorn deals combat damage
/// to a player, investigate that many times": two damage, two Clues, and
/// two investigations (rule 701.16a), not just two Clue tokens.
#[test]
fn inquisitor_eisenhorn_investigates_that_many_times() {
    let mut s = Scenario::new()
        .battlefield(P0, &[INQUISITOR_EISENHORN])
        .build();
    let eisenhorn = s.find_on_battlefield(P0, &INQUISITOR_EISENHORN).unwrap();
    s.object_mut(eisenhorn).unwrap().summoning_sick = false;
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[eisenhorn], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Clue Token")
            .count(),
        2
    );
    let investigations = s
        .history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::Investigated { player } if *player == P0))
        .count();
    assert_eq!(investigations, 2, "investigated twice");
}

/// Inquisitor Eisenhorn: "You may reveal the first card you draw each turn
/// as you draw it. Whenever you reveal an instant or sorcery card this way,
/// create Cherubael".
#[test]
fn inquisitor_eisenhorn_makes_cherubael_for_a_revealed_instant() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[INQUISITOR_EISENHORN])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::RevealDrawn { .. }))
    });
    let s = resolve_top(&option(&s, P0, 1));
    assert!(s.permanents().any(|o| o.card.name == "Cherubael"));
}

/// How many of the player's permanents are tokens whose name starts so.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name.starts_with(name))
        .count()
}

/// One of those tokens.
fn a_token(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.permanents()
        .find(|o| o.controller == player && o.card.is_token && o.card.name.starts_with(name))
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("no {name} token"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// A position with plenty of mana for both players and cards to draw.
fn rich() -> Scenario {
    let s = plenty(Scenario::new(), P0);
    plenty(s, P1)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
}

/// Passes until the stack is empty or something is to be decided.
fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

/// P0 casts Lightning Bolt from hand at the target, and it resolves (with
/// nothing that triggers on it).
fn bolt(s: &GameState, target: Target) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

/// The first P0 permanent's attack on P1, from a Scenario at the declare
/// attackers step.
fn attacking() -> Scenario {
    rich().step(Step::DeclareAttackers)
}

/// Abaddon the Despoiler: cascade for spells from hand with mana value at
/// most the life the opponents lost this turn, during your turn only.
#[test]
fn abaddon_the_despoiler_gives_cascade_up_to_the_life_lost() {
    let has_cascade = |s: &GameState, player: PlayerId, card: &OracleId| {
        let s = cast(s, player, card, vec![], Payment::from_pool());
        s.stack.len() == 2
    };
    let scenario = || {
        plenty(plenty(Scenario::new(), P0), P1)
            .battlefield(P0, &[ABADDON_THE_DESPOILER])
            .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, HILL_GIANT])
            .library(P0, &[FOREST, HILL_GIANT, ORNITHOPTER, MOUNTAIN])
    };
    let s = scenario().build();
    assert!(!has_cascade(&s, P0, &GRIZZLY_BEARS), "no life lost yet");
    let s = bolt(&s, Target::Player(P1));
    assert!(!has_cascade(&s, P0, &HILL_GIANT), "mana value 4, 3 lost");
    assert!(has_cascade(&s, P0, &GRIZZLY_BEARS));
    // Cascade itself: past the Forest and the Hill Giant to Ornithopter.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let hit = exiled(&s, &ORNITHOPTER);
    let s = settle(&cast_from(&s, P0, hit, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Abaddon the Despoiler: not from anywhere but the hand, nor on the
/// opponent's turn.
#[test]
fn abaddon_the_despoiler_only_on_your_turn_and_from_your_hand() {
    // A Bolt on the opponent's turn, after another: no cascade.
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(P1)
        .battlefield(P0, &[ABADDON_THE_DESPOILER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[ORNITHOPTER])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let first = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&first);
    assert_eq!(s.player(P1).life, 17);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    // Helbrute from the graveyard isn't cast from the hand.
    let mut s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ABADDON_THE_DESPOILER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .graveyard(P0, &[HELBRUTE, GRIZZLY_BEARS])
        .library(P0, &[ORNITHOPTER, ORNITHOPTER, ORNITHOPTER])
        .build();
    s = bolt(&s, Target::Player(P1));
    s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the second Bolt has cascade");
    s = resolve_top(&s);
    s = settle(&option(&s, P0, 0));
    assert_eq!(s.player(P1).life, 14);
    let helbrute = s.find_in_graveyard(P0, &HELBRUTE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, helbrute, vec![], pay).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Assault Intercessor: an opponent's creature dying costs its controller 2
/// life; your own costs nothing.
#[test]
fn assault_intercessor_punishes_dying_creatures() {
    let s = rich()
        .battlefield(P0, &[ASSAULT_INTERCESSOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let theirs = bolt(&s, obj(bf(&s, P1, &HILL_GIANT)));
    let theirs = settle(&theirs);
    assert_eq!((theirs.player(P0).life, theirs.player(P1).life), (20, 18));
    let mine = settle(&bolt(&s, obj(bf(&s, P0, &GRIZZLY_BEARS))));
    assert_eq!((mine.player(P0).life, mine.player(P1).life), (20, 20));
}

/// Atalan Jackal: combat damage to a player may fetch a tapped basic land.
#[test]
fn atalan_jackal_fetches_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[ATALAN_JACKAL])
        .library(P0, &[SOL_RING, FOREST, SOL_RING])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &ATALAN_JACKAL));
    let asked = resolve_top(&s);
    let no = option(&asked, P0, 0);
    assert!(no.find_on_battlefield(P0, &FOREST).is_none());
    let s = option(&asked, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
}

/// Be'lakor, the Dark Master: draws and loses for the Demons you control as
/// the ability resolves, itself included (the ruling).
#[test]
fn belakor_counts_demons_including_itself() {
    let s = rich()
        .battlefield(P0, &[PINK_HORROR])
        .battlefield(P1, &[PINK_HORROR])
        .hand(P0, &[BELAKOR_THE_DARK_MASTER, MURDER])
        .build();
    let entered = play(&s, P0, &BELAKOR_THE_DARK_MASTER, vec![]);
    assert_eq!(entered.stack.len(), 1, "not another Demon");
    let s = resolve_top(&entered);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).hand.len(), 3);
    // Gone by then: only the Pink Horror.
    let s = cast(
        &entered,
        P0,
        &MURDER,
        vec![obj(bf(&entered, P0, &BELAKOR_THE_DARK_MASTER))],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Be'lakor, the Dark Master: another Demon you control entering deals
/// damage equal to its own power, as the source.
#[test]
fn belakor_makes_entering_demons_deal_damage() {
    let s = rich()
        .battlefield(P0, &[BELAKOR_THE_DARK_MASTER])
        .hand(P0, &[PINK_HORROR, GRIZZLY_BEARS])
        .build();
    let bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(bears.stack.is_empty() && bears.pending.is_none());
    let s = play(&s, P0, &PINK_HORROR, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
}

/// Belisarius Cawl: {T} and two other untapped artifacts make an Astartes
/// Warrior; it can't tap itself twice.
#[test]
fn belisarius_cawl_makes_warriors() {
    let s = Scenario::new()
        .battlefield(P0, &[BELISARIUS_CAWL, SOL_RING, ORNITHOPTER])
        .build();
    let cawl = bf(&s, P0, &BELISARIUS_CAWL);
    let ring = bf(&s, P0, &SOL_RING);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let i = ability_index(&s, cawl, "Ultima Founding");
    assert!(activate(&s, P0, cawl, i, vec![], tapping(&[cawl, ring])).is_err());
    assert!(activate(&s, P0, cawl, i, vec![], tapping(&[ring])).is_err());
    let s = resolve_top(&activate(&s, P0, cawl, i, vec![], tapping(&[ring, thopter])).unwrap());
    assert_eq!(tokens(&s, P0, "Astartes Warrior"), 1);
    let warrior = a_token(&s, P0, "Astartes Warrior");
    assert_eq!(pt(&s, warrior), (2, 2));
    assert!(s.has_keyword(warrior, Keyword::Vigilance));
    assert!(s.object(ring).unwrap().tapped && s.object(cawl).unwrap().tapped);
}

/// Belisarius Cawl: X creatures tapped look at X cards, and an artifact may
/// be taken from them.
#[test]
fn belisarius_cawl_looks_at_x_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[BELISARIUS_CAWL, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[FOREST, ORNITHOPTER, SOL_RING])
        .build();
    let cawl = bf(&s, P0, &BELISARIUS_CAWL);
    let two = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let i = ability_index(&s, cawl, "Master of Machines");
    let asked = resolve_top(&activate_x(&s, P0, cawl, i, vec![], tapping(&two), 2).unwrap());
    let thopter = find_in_library(&asked, P0, &ORNITHOPTER).unwrap();
    let ring = find_in_library(&asked, P0, &SOL_RING).unwrap();
    let forest = find_in_library(&asked, P0, &FOREST).unwrap();
    for no in [ring, forest] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![no],
        };
        assert!(apply(&asked, action, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&asked, P0, vec![thopter]);
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert_eq!(s.player(P0).library, vec![ring, forest]);
    let s = choose(&asked, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
}

/// Birth of the Imperium: a Warrior, then an opponent's sacrifice, then two
/// cards if they control fewer creatures.
#[test]
fn birth_of_the_imperium_chapters() {
    let s = rich()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BIRTH_OF_THE_IMPERIUM])
        .build();
    let s = settle(&play(&s, P0, &BIRTH_OF_THE_IMPERIUM, vec![]));
    assert_eq!(tokens(&s, P0, "Astartes Warrior"), 1);
    let s = Scenario::new()
        .battlefield(P0, &[BIRTH_OF_THE_IMPERIUM, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .turn(3)
        .step(Step::Upkeep)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // Chapter III on P0's next turn: one creature each, so no cards.
    let third = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P0
                && s.turn.number > 3
                && s.turn.step == Step::PrecombatMain
                && !s.stack.is_empty()
        })
    };
    let even = third(&s);
    let hand = even.player(P0).hand.len();
    assert_eq!(resolve_top(&even).player(P0).hand.len(), hand);
    let mut fewer = even.clone();
    let giant = bf(&fewer, P1, &HILL_GIANT);
    fewer.object_mut(giant).unwrap().controller = P0;
    let fewer = resolve_top(&fewer);
    assert_eq!(fewer.player(P0).hand.len(), hand + 2);
    assert!(
        fewer
            .find_on_battlefield(P0, &BIRTH_OF_THE_IMPERIUM)
            .is_none()
    );
}

/// Blood for the Blood God!: {1} less for each creature that died this turn,
/// never less than {B}{B}{R} (the ruling); discard, draw eight, 8 damage, and
/// it's exiled.
#[test]
fn blood_for_the_blood_god_costs_less_and_exiles_itself() {
    let build = |died: u32, black: u32, red: u32| {
        Scenario::new()
            .creatures_died_this_turn(died)
            .mana(P0, ManaType::Black, black)
            .mana(P0, ManaType::Red, red)
            .hand(P0, &[BLOOD_FOR_THE_BLOOD_GOD, FOREST, SHOCK])
            .unknown_library(P0, 10)
            .build()
    };
    let cast_it = |s: &GameState| {
        try_cast(
            s,
            P0,
            &BLOOD_FOR_THE_BLOOD_GOD,
            vec![],
            Payment::from_pool(),
        )
    };
    assert!(cast_it(&build(6, 3, 1)).is_err());
    assert!(cast_it(&build(6, 4, 1)).is_ok());
    assert!(cast_it(&build(10, 1, 1)).is_err());
    let s = resolve_top(&cast_it(&build(10, 2, 1)).unwrap());
    assert_eq!(s.player(P0).hand.len(), 8);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P1).life, 12);
    exiled(&s, &BLOOD_FOR_THE_BLOOD_GOD);
}

/// Callidus Assassin: as a copy it enters tapped with the ability, which
/// destroys another creature with its name; both abilities the copied
/// creature and it have trigger.
#[test]
fn callidus_assassin_copies_and_destroys() {
    let s = rich()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[CALLIDUS_ASSASSIN])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let asked = play(&s, P0, &CALLIDUS_ASSASSIN, vec![]);
    let s = act(
        &asked,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![giant],
        },
    );
    let copy = s.find_on_battlefield_named(P0, "Hill Giant").unwrap();
    assert!(s.object(copy).unwrap().tapped);
    let refused = |t: ObjectId| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(t)],
        };
        apply(&s, action, &ApplyFlags::NONE).is_err()
    };
    assert!(refused(copy));
    assert!(refused(bf(&s, P1, &GRIZZLY_BEARS)));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(
        none.object(giant)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Callidus Assassin: copying nothing, it's an untapped 3/3 without the
/// ability (the ruling).
#[test]
fn callidus_assassin_may_copy_nothing() {
    let s = rich()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CALLIDUS_ASSASSIN])
        .build();
    let s = choose(&play(&s, P0, &CALLIDUS_ASSASSIN, vec![]), P0, vec![]);
    let it = bf(&s, P0, &CALLIDUS_ASSASSIN);
    assert_eq!(pt(&s, it), (3, 3));
    assert!(!s.object(it).unwrap().tapped);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Chaos Defiler: as it enters and as it dies, the opponent's nonland
/// permanent you choose (no target) is destroyed.
#[test]
fn chaos_defiler_destroys_as_it_enters_and_dies() {
    let s = rich()
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[HILL_GIANT, SOL_RING, FOREST])
        .hand(P0, &[CHAOS_DEFILER, MURDER])
        .build();
    let s = resolve_top(&play(&s, P0, &CHAOS_DEFILER, vec![]));
    for no in [bf(&s, P1, &FOREST), bf(&s, P0, &SOL_RING)] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![no],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let ring = bf(&s, P1, &SOL_RING);
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    let defiler = bf(&s, P0, &CHAOS_DEFILER);
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![obj(defiler)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Chaos Mutation: at most one target for each controller; each reveals to
/// a creature card and puts the rest on the bottom.
#[test]
fn chaos_mutation_transmogrifies_one_creature_of_each_player() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER])
        .hand(P0, &[CHAOS_MUTATION])
        .library(P0, &[FOREST, SERRA_ANGEL, SOL_RING])
        .library(P1, &[SOL_RING, FOREST, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let cast_at =
        |targets: Vec<Target>| try_cast(&s, P0, &CHAOS_MUTATION, targets, Payment::from_pool());
    assert!(cast_at(vec![obj(giant), obj(thopter)]).is_err());
    assert!(cast_at(vec![]).is_ok());
    let both = settle(&cast_at(vec![obj(bears), obj(giant)]).unwrap());
    assert!(both.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(both.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(both.player(P0).library.len(), 2);
    assert_eq!(
        both.object(*both.player(P0).library.first().unwrap())
            .unwrap()
            .card
            .name,
        "Sol Ring"
    );
    assert!(both.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let library: Vec<_> = both.player(P1).library.clone();
    assert_eq!(library.len(), 3);
    assert_eq!(both.object(library[0]).unwrap().card.name, "Hill Giant");
    assert_eq!(both.exile.len(), 2);
}

/// Commissar Severina Raine: each opponent loses life for the other
/// attackers; {2} and another creature are 2 life and a card.
#[test]
fn commissar_severina_raine_leads_and_executes() {
    let s = attacking()
        .battlefield(
            P0,
            &[
                COMMISSAR_SEVERINA_RAINE,
                GRIZZLY_BEARS,
                HILL_GIANT,
                ORNITHOPTER,
            ],
        )
        .build();
    let raine = bf(&s, P0, &COMMISSAR_SEVERINA_RAINE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s2 = attack(&s, P0, &[raine, bears, bf(&s, P0, &HILL_GIANT)], P1);
    assert_eq!(resolve_top(&s2).player(P1).life, 18);
    let alone = attack(&s, P0, &[raine], P1);
    assert_eq!(resolve_top(&alone).player(P1).life, 20);
    let i = ability_index(&s2, raine, "Summary Execution");
    let mana = |s: Scenario| s.mana(P0, ManaType::Colorless, 2).unknown_library(P0, 3);
    let s = mana(Scenario::new())
        .battlefield(P0, &[COMMISSAR_SEVERINA_RAINE, GRIZZLY_BEARS])
        .build();
    let raine = bf(&s, P0, &COMMISSAR_SEVERINA_RAINE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(activate(&s, P0, raine, i, vec![], sacrificing(raine)).is_err());
    let s = resolve_top(&activate(&s, P0, raine, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Company Commander: one Soldier for the one opponent, and deathtouch for
/// the team as it attacks.
#[test]
fn company_commander_brings_a_soldier_and_deathtouch() {
    let s = rich().hand(P0, &[COMPANY_COMMANDER]).build();
    let s = settle(&play(&s, P0, &COMPANY_COMMANDER, vec![]));
    assert_eq!(tokens(&s, P0, "Soldier"), 1);
    let s = attacking()
        .battlefield(P0, &[COMPANY_COMMANDER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &COMPANY_COMMANDER)], P1));
    let deathtouch = |p, c: &OracleId| s.has_keyword(bf(&s, p, c), Keyword::Deathtouch);
    assert!(deathtouch(P0, &COMPANY_COMMANDER) && deathtouch(P0, &GRIZZLY_BEARS));
    assert!(!deathtouch(P1, &HILL_GIANT));
}

/// Cybernetica Datasmith: one target player draws, another gets a Robot,
/// which can't block; the Datasmith has protection from Robots.
#[test]
fn cybernetica_datasmith_draws_and_makes_a_robot() {
    let s = rich().battlefield(P0, &[CYBERNETICA_DATASMITH]).build();
    let smith = bf(&s, P0, &CYBERNETICA_DATASMITH);
    let i = ability_index(&s, smith, "Field Reprogramming");
    let go = |targets: Vec<Target>| activate(&s, P0, smith, i, targets, Payment::from_pool());
    let (me, you) = (Target::Player(P0), Target::Player(P1));
    assert!(go(vec![me, me]).is_err());
    assert!(go(vec![me]).is_err());
    let yours = resolve_top(&go(vec![me, you]).unwrap());
    assert_eq!(yours.player(P0).hand.len(), 1);
    assert_eq!(tokens(&yours, P1, "Robot"), 1);
    let robot = a_token(&yours, P1, "Robot");
    assert_eq!(pt(&yours, robot), (4, 4));
    assert!(yours.cant_block(robot));
    // Rule 702.16b: no Robot's ability can target it.
    let targets = |source| {
        yours.legal_targets(
            &mtg_engine::target::TargetSpec::creature(),
            P1,
            Some(source),
        )
    };
    assert!(!targets(robot).contains(&obj(smith)));
    assert!(targets(robot).contains(&obj(robot)));
    assert!(targets(smith).contains(&obj(smith)));
    let mine = resolve_top(&go(vec![you, me]).unwrap());
    assert_eq!(mine.player(P1).hand.len(), 1);
    assert_eq!(tokens(&mine, P0, "Robot"), 1);
}

/// Deathleaper, Terror Weapon: double strike for your creatures that entered
/// this turn, itself included, and no others.
#[test]
fn deathleaper_gives_new_creatures_double_strike() {
    let s = rich()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[DEATHLEAPER_TERROR_WEAPON, GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &DEATHLEAPER_TERROR_WEAPON, vec![]);
    let double = |s: &GameState, c: &OracleId| s.has_keyword(bf(s, P0, c), Keyword::DoubleStrike);
    assert!(double(&s, &DEATHLEAPER_TERROR_WEAPON) && double(&s, &GRIZZLY_BEARS));
    assert!(!double(&s, &HILL_GIANT));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(!double(&s, &DEATHLEAPER_TERROR_WEAPON));
}

/// Deny the Witch: counters a spell or an ability, and its controller loses
/// life for the creatures you control.
#[test]
fn deny_the_witch_counters_spells_and_abilities() {
    let s = rich()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[COMMISSAR_SEVERINA_RAINE, ORNITHOPTER])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[DENY_THE_WITCH])
        .active_player(P1)
        .build();
    let bolted = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let spell = spell_at(&bolted, 0);
    let bolted = act(&bolted, GameAction::pass(P1));
    let countered = settle(&cast(
        &bolted,
        P0,
        &DENY_THE_WITCH,
        vec![obj(spell)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (countered.player(P0).life, countered.player(P1).life),
        (20, 18)
    );
    let raine = bf(&s, P1, &COMMISSAR_SEVERINA_RAINE);
    let i = ability_index(&s, raine, "Summary Execution");
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let used = activate(&s, P1, raine, i, vec![], sacrificing(thopter)).unwrap();
    let ability = used.stack[0].source_object();
    let used = act(&used, GameAction::pass(P1));
    let targets = used.legal_targets(&mtg_engine::target::TargetSpec::stack_ability(), P0, None);
    let target = targets.first().cloned().unwrap_or(obj(ability));
    let s = settle(&cast(
        &used,
        P0,
        &DENY_THE_WITCH,
        vec![target],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18, "no life gained, 2 lost");
    assert!(s.player(P1).hand.len() == 1, "no card drawn");
}

/// Drach'Nyen: exiles up to one creature, and the equipped creature gets
/// menace and +X/+0 for the exiled card's power.
#[test]
fn drachnyen_wields_the_exiled_power() {
    let s = rich()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DRACHNYEN])
        .build();
    let entered = play(&s, P0, &DRACHNYEN, vec![]);
    let equip = |s: &GameState| {
        let s = resolve_top(s);
        let sword = bf(&s, P0, &DRACHNYEN);
        let i = ability_index(&s, sword, "Equip");
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = activate(&s, P0, sword, i, vec![obj(bears)], Payment::from_pool()).unwrap();
        let s = resolve_top(&s);
        (pt(&s, bears), s.has_keyword(bears, Keyword::Menace))
    };
    let giant = bf(&s, P1, &HILL_GIANT);
    let exiling = choose_targets(&entered, P0, vec![obj(giant)]);
    assert_eq!(equip(&exiling), ((5, 2), true));
    let nothing = choose_targets(&entered, P0, vec![]);
    assert_eq!(equip(&nothing), ((2, 2), true));
}

/// Epistolary Librarian: a free spell from hand up to the number of
/// attacking creatures.
#[test]
fn epistolary_librarian_casts_up_to_the_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EPISTOLARY_LIBRARIAN, HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let both = [bf(&s, P0, &EPISTOLARY_LIBRARIAN), bf(&s, P0, &HILL_GIANT)];
    let asked = resolve_top(&attack(&s, P0, &both, P1));
    let angel = asked.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let bears = asked.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&asked, P0, angel, vec![], free()).is_err());
    let cast = settle(&cast_from(&asked, P0, bears, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let declined = option(&asked, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 2);
    // Alone it could cast only a spell with mana value 1 or less.
    let alone = resolve_top(&attack(&s, P0, &both[..1], P1));
    assert!(cast_from(&alone, P0, bears, vec![], free()).is_err());
}

/// Exalted Flamer of Tzeentch: an instant or sorcery back at random each
/// upkeep, and 1 damage for each one cast.
#[test]
fn exalted_flamer_returns_and_burns() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[EXALTED_FLAMER_OF_TZEENTCH])
            .graveyard(P0, &[GRIZZLY_BEARS, SHOCK]),
        P0,
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = rich()
        .battlefield(P0, &[EXALTED_FLAMER_OF_TZEENTCH])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .build();
    let quiet = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(quiet.stack.len(), 1);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(resolve_top(&s).player(P1).life, 19);
}

/// Exterminatus: destroys every nonland permanent, the opponents'
/// indestructible ones included, but not your own indestructible ones.
#[test]
fn exterminatus_destroys_indestructible_things_of_opponents() {
    let s = rich()
        .battlefield(P0, &[DARKSTEEL_COLOSSUS, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[DARKSTEEL_COLOSSUS, SOL_RING, FOREST])
        .hand(P0, &[EXTERMINATUS])
        .build();
    let s = play(&s, P0, &EXTERMINATUS, vec![]);
    let left = |p| {
        s.permanents_controlled_by(p)
            .into_iter()
            .map(|id| s.object(id).unwrap().card.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(left(P0), ["Darksteel Colossus", "Forest"]);
    assert_eq!(left(P1), ["Forest"]);
}

/// Gargoyle Flock: a flying Gargoyle at your end step if a creature entered
/// under your control this turn, itself included.
#[test]
fn gargoyle_flock_makes_a_gargoyle_if_a_creature_entered() {
    let s = rich().hand(P0, &[GARGOYLE_FLOCK]).build();
    let s = through_end_step(&play(&s, P0, &GARGOYLE_FLOCK, vec![]));
    assert_eq!(tokens(&s, P0, "Tyranid Gargoyle"), 1);
    let gargoyle = a_token(&s, P0, "Tyranid Gargoyle");
    assert_eq!(pt(&s, gargoyle), (1, 1));
    assert!(s.has_keyword(gargoyle, Keyword::Flying));
    let s = rich().battlefield(P0, &[GARGOYLE_FLOCK]).build();
    let s = through_end_step(&s);
    assert_eq!(tokens(&s, P0, "Tyranid Gargoyle"), 0);
}

/// Ghyrson Starn, Kelermorph: 2 more damage to whatever another source you
/// control dealt exactly 1 damage, a player or a permanent.
#[test]
fn ghyrson_starn_adds_two_damage() {
    let s = rich()
        .battlefield(P0, &[GHYRSON_STARN_KELERMORPH, PRODIGAL_SORCERER])
        .battlefield(P1, &[HILL_GIANT, PRODIGAL_SORCERER])
        .hand(P0, &[SHOCK])
        .build();
    let ping = |s: &GameState, who: PlayerId, target: Target| {
        let tim = bf(s, who, &PRODIGAL_SORCERER);
        resolve_top(&activate(s, who, tim, 0, vec![target], Payment::from_pool()).unwrap())
    };
    let face = ping(&s, P0, Target::Player(P1));
    assert_eq!(face.stack.len(), 1);
    assert_eq!(settle(&face).player(P1).life, 17);
    let giant = bf(&s, P1, &HILL_GIANT);
    let creature = settle(&ping(&s, P0, obj(giant)));
    assert!(creature.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(creature.player(P1).life, 20);
    // Two damage isn't exactly 1, and Ghyrson's own damage isn't another's.
    let shock = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert!(shock.stack.is_empty());
    // An opponent's source.
    let s = act(&s, GameAction::pass(P0));
    let theirs = ping(&s, P1, Target::Player(P0));
    assert!(theirs.stack.is_empty());
}

/// Ghyrson Starn, Kelermorph: 1 damage to several things at once triggers
/// for each (the ruling): Pestilence to two creatures and two players, but
/// not for Ghyrson itself being the only other.
#[test]
fn ghyrson_starn_triggers_for_each_thing_dealt_one_damage() {
    let s = rich()
        .battlefield(P0, &[PESTILENCE, GHYRSON_STARN_KELERMORPH])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let pestilence = bf(&s, P0, &PESTILENCE);
    let i = s
        .abilities_of(pestilence)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, pestilence, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    // Both players, Hill Giant and Ghyrson.
    assert_eq!(s.stack.len(), 4);
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Helbrute: from the graveyard for its mana and another creature card
/// exiled, at sorcery speed.
#[test]
fn helbrute_returns_for_another_creature_card() {
    let s = rich()
        .graveyard(P0, &[HELBRUTE, GRIZZLY_BEARS, SHOCK])
        .build();
    let brute = s.find_in_graveyard(P0, &HELBRUTE).unwrap();
    let exiling = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    };
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(cast_from(&s, P0, brute, vec![], Payment::from_pool()).is_err());
    assert!(cast_from(&s, P0, brute, vec![], exiling(brute)).is_err());
    assert!(cast_from(&s, P0, brute, vec![], exiling(shock)).is_err());
    let s = resolve_top(&cast_from(&s, P0, brute, vec![], exiling(bears)).unwrap());
    assert!(s.has_keyword(bf(&s, P0, &HELBRUTE), Keyword::Haste));
    exiled(&s, &GRIZZLY_BEARS);
}

/// Inquisitor Greyfax: +1/+0 and vigilance for your other creatures; {1},
/// {T}: tap an opponent's creature and investigate.
#[test]
fn inquisitor_greyfax_leads_and_investigates() {
    let s = rich()
        .battlefield(P0, &[INQUISITOR_GREYFAX, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (greyfax, bears) = (bf(&s, P0, &INQUISITOR_GREYFAX), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(pt(&s, greyfax), (3, 3));
    assert_eq!(pt(&s, bears), (3, 2));
    assert_eq!(pt(&s, giant), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(!s.has_keyword(giant, Keyword::Vigilance));
    assert!(use_ability(&s, P0, &INQUISITOR_GREYFAX, "Hunt", vec![obj(bears)]).is_err());
    let s =
        resolve_top(&use_ability(&s, P0, &INQUISITOR_GREYFAX, "Hunt", vec![obj(giant)]).unwrap());
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(tokens(&s, P0, "Clue"), 1);
}

/// Kill! Maim! Burn!: one mode, or all three.
#[test]
fn kill_maim_burn_modes() {
    let s = rich()
        .battlefield(P1, &[SOL_RING, HILL_GIANT])
        .hand(P0, &[KILL_MAIM_BURN])
        .build();
    let (ring, giant) = (obj(bf(&s, P1, &SOL_RING)), obj(bf(&s, P1, &HILL_GIANT)));
    let you = Target::Player(P1);
    let card = s.find_in_hand(P0, &KILL_MAIM_BURN).unwrap();
    let with = |modes: Vec<usize>, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(modes)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with(vec![], vec![]).is_err());
    let burn = resolve_top(&with(vec![2], vec![you]).unwrap());
    assert_eq!(burn.player(P1).life, 17);
    assert_eq!(burn.permanents_controlled_by(P1).len(), 2);
    let all = resolve_top(&with(vec![0, 1, 2], vec![ring, giant, you]).unwrap());
    assert_eq!(all.player(P1).life, 17);
    assert!(all.permanents_controlled_by(P1).is_empty());
}

/// Lucius the Eternal: exiled as it dies, it returns when the chosen
/// creature leaves the battlefield, however it leaves.
#[test]
fn lucius_the_eternal_returns_when_the_chosen_creature_leaves() {
    let s = rich()
        .battlefield(P0, &[LUCIUS_THE_ETERNAL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[MURDER, UNSUMMON, LIGHTNING_BOLT])
        .build();
    let lucius = bf(&s, P0, &LUCIUS_THE_ETERNAL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &MURDER, vec![obj(lucius)]);
    let chosen = choose_targets(&s, P0, vec![obj(giant)]);
    let s = resolve_top(&chosen);
    exiled(&s, &LUCIUS_THE_ETERNAL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let other = settle(&play(&s, P0, &UNSUMMON, vec![obj(bears)]));
    assert!(other.find_on_battlefield(P0, &LUCIUS_THE_ETERNAL).is_none());
    let bounced = settle(&play(&s, P0, &UNSUMMON, vec![obj(giant)]));
    assert!(
        bounced
            .find_on_battlefield(P0, &LUCIUS_THE_ETERNAL)
            .is_some()
    );
    assert!(bounced.exile.is_empty());
    let killed = settle(&play(&s, P0, &LIGHTNING_BOLT, vec![obj(giant)]));
    assert!(
        killed
            .find_on_battlefield(P0, &LUCIUS_THE_ETERNAL)
            .is_some()
    );
    // Gone before the ability resolves: Lucius stays in the graveyard (the
    // ruling).
    let gone = settle(&play(&chosen, P0, &UNSUMMON, vec![obj(giant)]));
    assert!(gone.find_in_graveyard(P0, &LUCIUS_THE_ETERNAL).is_some());
}

/// Magnus the Red: {1} less for each creature token you control, for
/// instants and sorceries, and a Spawn for combat damage.
#[test]
fn magnus_the_red_makes_spawn_and_cheaper_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGNUS_THE_RED])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION, HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &MAGNUS_THE_RED));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(tokens(&s, P0, "Spawn"), 1);
    assert_eq!(pt(&s, a_token(&s, P0, "Spawn")), (3, 3));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let with = |n: usize| try_cast(&s, P0, &DIVINATION, vec![], Payment::tap(&islands[..n]));
    assert!(with(1).is_err());
    assert!(with(2).is_ok());
}

/// Malanthrope: exiles a graveyard, with a +1/+1 counter for each creature
/// card in it.
#[test]
fn malanthrope_scavenges_a_graveyard() {
    let s = rich()
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK, HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MALANTHROPE])
        .build();
    let s = play(&s, P0, &MALANTHROPE, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(pt(&s, bf(&s, P0, &MALANTHROPE)), (4, 4));
}

/// Marneus Calgar: {6} for two Warriors, which entering together draw one
/// card.
#[test]
fn marneus_calgar_draws_once_for_tokens_together() {
    let s = rich().battlefield(P0, &[MARNEUS_CALGAR]).build();
    let s = use_ability(&s, P0, &MARNEUS_CALGAR, "Chapter Master", vec![]).unwrap();
    let s = settle(&s);
    assert_eq!(tokens(&s, P0, "Astartes Warrior"), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Mawloc: fights an opponent's creature, exiled if it would die this turn
/// for any reason (the ruling), and X +1/+1 counters.
#[test]
fn mawloc_fights_and_exiles() {
    let s = rich()
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[MAWLOC, LIGHTNING_BOLT])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let entered = |x| resolve_top(&cast_x(&s, P0, &MAWLOC, vec![], x, Payment::from_pool()));
    // X = 3: 5 damage kills the Angel, which is exiled.
    let s3 = entered(3);
    assert_eq!(pt(&s3, bf(&s3, P0, &MAWLOC)), (5, 5));
    let s3 = resolve_top(&choose_targets(&s3, P0, vec![obj(angel)]));
    exiled(&s3, &SERRA_ANGEL);
    assert!(s3.find_on_battlefield(P0, &MAWLOC).is_some());
    // X = 0: Mawloc dies, and the Angel is exiled when a Bolt kills it.
    let s0 = resolve_top(&choose_targets(&entered(0), P0, vec![obj(angel)]));
    assert!(s0.find_in_graveyard(P0, &MAWLOC).is_some());
    let s0 = bolt(&s0, obj(angel));
    exiled(&s0, &SERRA_ANGEL);
    // Up to one target.
    let none = resolve_top(&choose_targets(&entered(1), P0, vec![]));
    assert_eq!(none.permanents_controlled_by(P1).len(), 2);
    // X = 5 also draws a card.
    let s5 = entered(5);
    let hand = s5.player(P0).hand.len();
    let s5 = settle(&choose_targets(&s5, P0, vec![]));
    assert_eq!(s5.player(P0).hand.len(), hand + 1);
}

/// Mutalith Vortex Beast: one flip: a card if won, 3 damage to the opponent
/// if lost.
#[test]
fn mutalith_vortex_beast_flips_for_the_opponent() {
    let (mut won, mut lost) = (0, 0);
    for seed in 0..12 {
        let s = rich().seed(seed).hand(P0, &[MUTALITH_VORTEX_BEAST]).build();
        let mut s = resolve_top(&play(&s, P0, &MUTALITH_VORTEX_BEAST, vec![]));
        if s.pending.is_some() {
            s = option(&s, P0, 0);
        }
        match (s.player(P0).hand.len(), s.player(P1).life) {
            (1, 20) => won += 1,
            (0, 17) => lost += 1,
            other => panic!("{other:?}"),
        }
    }
    assert!(won > 0 && lost > 0);
}

/// Neyam Shai Murad: the damaged player gets their targeted permanent card
/// back, then chooses the permanent card you put onto the battlefield.
#[test]
fn neyam_shai_murad_trades_permanent_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[NEYAM_SHAI_MURAD])
        .graveyard(P0, &[SERRA_ANGEL, FOREST, SHOCK])
        .graveyard(P1, &[HILL_GIANT, SHOCK])
        .build();
    let s = hit_unblocked_to_targets(&s, bf(&s, P0, &NEYAM_SHAI_MURAD));
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let no = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(shock)],
    };
    assert!(apply(&s, no, &ApplyFlags::NONE).is_err());
    let asked = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    let declined = option(&asked, P0, 0);
    assert!(declined.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = option(&asked, P0, 1);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    // The opponent chooses among the permanent cards in your graveyard.
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let no = GameAction::ChooseObjects {
        player: P1,
        objects: vec![shock],
    };
    assert!(apply(&s, no, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// P0's `attacker` hits P1 unblocked, up to its trigger's targets.
fn hit_unblocked_to_targets(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack(&to_declare_attackers(s), P0, &[attacker], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    })
}

/// Pink Horror: 2 damage for each instant or sorcery, and two Blue Horrors
/// as it dies, which deal 1.
#[test]
fn pink_horror_splits_into_blue_horrors() {
    let s = rich()
        .battlefield(P0, &[PINK_HORROR])
        .hand(P0, &[MURDER, SHOCK])
        .build();
    let you = Target::Player(P1);
    let pink = bf(&s, P0, &PINK_HORROR);
    let s = cast(&s, P0, &MURDER, vec![obj(pink)], Payment::from_pool());
    let s = settle(&choose_targets(&s, P0, vec![you]));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(tokens(&s, P0, "Blue Horror"), 2);
    let blue = a_token(&s, P0, "Blue Horror");
    assert_eq!(pt(&s, blue), (2, 2));
    assert_eq!(s.object(blue).unwrap().card.name, "Blue Horror");
    let s = cast(&s, P0, &SHOCK, vec![you], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![you]);
    let s = settle(&choose_targets(&s, P0, vec![you]));
    assert_eq!(s.player(P1).life, 14);
}

/// Primaris Chaplain: battle cry for the others, indestructible for itself.
#[test]
fn primaris_chaplain_attacks_indestructible() {
    let s = attacking()
        .battlefield(P0, &[PRIMARIS_CHAPLAIN, GRIZZLY_BEARS])
        .build();
    let (chaplain, bears) = (bf(&s, P0, &PRIMARIS_CHAPLAIN), bf(&s, P0, &GRIZZLY_BEARS));
    let s = settle(&attack(&s, P0, &[chaplain, bears], P1));
    assert_eq!(pt(&s, bears), (3, 2));
    assert_eq!(pt(&s, chaplain), (3, 3));
    assert!(s.has_keyword(chaplain, Keyword::Indestructible));
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
}

/// Ravener: the target creature must attack the opponent this turn; an
/// opponent's creature can't attack its own controller, so nothing.
#[test]
fn ravener_forces_an_attack() {
    let s = rich()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[RAVENER])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&cast_x(&s, P0, &RAVENER, vec![], 2, Payment::from_pool()));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![obj(giant), Target::Player(P1)],
    ));
    assert_eq!(pt(&s, bf(&s, P0, &RAVENER)), (2, 2));
    let s = to_declare_attackers_only(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[giant], P1).is_ok());
}

/// To P0's declare attackers decision (which `advance_until` would answer
/// with no attackers).
fn to_declare_attackers_only(s: &GameState) -> GameState {
    at_declare_attackers(s)
}

/// Shadow in the Warp: {2} less for your first creature spell each turn, and
/// 2 damage for an opponent's first noncreature spell, those cast before it
/// was there counted (the ruling).
#[test]
fn shadow_in_the_warp_counts_first_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_IN_THE_WARP])
        .mana(P0, ManaType::Red, 2)
        .hand(P0, &[HILL_GIANT, HILL_GIANT])
        .build();
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_IN_THE_WARP])
        .mana(P0, ManaType::Red, 6)
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = play(&s, P0, &HILL_GIANT, vec![]);
    let left = s.player(P0).mana_pool.units.len();
    assert_eq!(
        left,
        7 - 1 - 4,
        "the Bears cost {{G}}, the Giant its full cost"
    );
    // The opponent's first noncreature spell.
    let s = rich()
        .active_player(P1)
        .battlefield(P0, &[SHADOW_IN_THE_WARP])
        .hand(P1, &[ORNITHOPTER, SHOCK, SHOCK])
        .build();
    let you = vec![Target::Player(P0)];
    let s = cast(&s, P1, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = cast(&s, P1, &SHOCK, you.clone(), Payment::from_pool());
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let s = cast(&s, P1, &SHOCK, you, Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "only the first");
}

/// Shadow in the Warp: a noncreature spell cast before it entered was the
/// first (the ruling).
#[test]
fn shadow_in_the_warp_sees_earlier_spells() {
    let s = rich()
        .active_player(P0)
        .hand(P0, &[SHADOW_IN_THE_WARP])
        .hand(P1, &[SHOCK, SHOCK])
        .build();
    let you = vec![Target::Player(P0)];
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &SHOCK, you.clone(), Payment::from_pool());
    let s = resolve_top(&s);
    let s = play(&s, P0, &SHADOW_IN_THE_WARP, vec![]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &SHOCK, you, Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Sister Hospitaller: a creature card back, and life for its mana value.
#[test]
fn sister_hospitaller_returns_a_creature() {
    let s = rich()
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .hand(P0, &[SISTER_HOSPITALLER])
        .build();
    let s = play(&s, P0, &SISTER_HOSPITALLER, vec![]);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 25);
}

/// Sister Repentia: 2 life and two cards as it dies; miracle {W}{B}.
#[test]
fn sister_repentia_dies_and_is_drawn() {
    let s = rich()
        .battlefield(P0, &[SISTER_REPENTIA])
        .hand(P0, &[SHOCK])
        .build();
    let it = bf(&s, P0, &SISTER_REPENTIA);
    let s = settle(&play(&s, P0, &SHOCK, vec![obj(it)]));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[PLAINS, SWAMP])
        .library(P0, &[SISTER_REPENTIA, FOREST])
        .build();
    let s = advance_until(&s, |s| matches!(s.pending, Some(Decision::Miracle { .. })));
    let s = resolve_top(&option(&s, P0, 1));
    let card = s.find_in_hand(P0, &SISTER_REPENTIA).unwrap();
    let lands = [bf(&s, P0, &PLAINS), bf(&s, P0, &SWAMP)];
    let pay = Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&lands)
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], pay).unwrap());
    assert!(s.find_on_battlefield(P0, &SISTER_REPENTIA).is_some());
}

/// The First Tyrannic War I: a creature with {X} in its mana cost enters
/// with a +1/+1 counter for each land you control; another doesn't.
#[test]
fn the_first_tyrannic_war_puts_a_creature_onto_the_battlefield() {
    let s = rich()
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .battlefield(P1, &[MAWLOC, ZOANTHROPE])
        .hand(
            P0,
            &[THE_FIRST_TYRANNIC_WAR, MAWLOC, GRIZZLY_BEARS, CLONE, SHOCK],
        )
        .build();
    let asked = resolve_top(&play(&s, P0, &THE_FIRST_TYRANNIC_WAR, vec![]));
    let with = |card: &OracleId| {
        let id = asked.find_in_hand(P0, card).unwrap();
        choose(&asked, P0, vec![id])
    };
    let mawloc = with(&MAWLOC);
    assert_eq!(pt(&mawloc, bf(&mawloc, P0, &MAWLOC)), (5, 5));
    let bears = with(&GRIZZLY_BEARS);
    assert_eq!(pt(&bears, bf(&bears, P0, &GRIZZLY_BEARS)), (2, 2));
    // A copy of a creature with {X} in its mana cost gets them (the ruling).
    let clone = with(&CLONE);
    let theirs = clone
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Mawloc")
        .unwrap()
        .id;
    let clone = choose(&clone, P0, vec![theirs]);
    let copy = clone.find_on_battlefield_named(P0, "Mawloc").unwrap();
    assert_eq!(pt(&clone, copy), (5, 5));
    // And it's optional.
    let none = choose(&asked, P0, vec![]);
    assert_eq!(none.creatures_controlled_by(P0).len(), 0);
}

/// The First Tyrannic War II: doubles each kind of counter.
#[test]
fn the_first_tyrannic_war_doubles_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FIRST_TYRANNIC_WAR, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .counters(P0, &GRIZZLY_BEARS, CounterKind::from_key("charge"), 1)
        .unknown_library(P0, 5)
        .turn(3)
        .step(Step::Upkeep)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    let counters = |k: &CounterKind| s.object(bears).unwrap().counters.get(k).copied();
    assert_eq!(counters(&CounterKind::PlusOnePlusOne), Some(6));
    assert_eq!(counters(&CounterKind::from_key("charge")), Some(2));
}

/// The Flesh Is Weak: your creatures with +1/+1 counters are artifacts too;
/// nonartifact creatures get -1/-1 at once, so a 1-toughness creature dies
/// before it could get a counter (the ruling).
#[test]
fn the_flesh_is_weak_perfects_the_strong() {
    let s = rich()
        .battlefield(P0, &[GRIZZLY_BEARS, SISTER_REPENTIA, ORNITHOPTER])
        .battlefield(P1, &[HILL_GIANT, ORNITHOPTER])
        .hand(P0, &[THE_FLESH_IS_WEAK])
        .build();
    let s = play(&s, P0, &THE_FLESH_IS_WEAK, vec![]);
    assert!(s.find_in_graveyard(P0, &SISTER_REPENTIA).is_some());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (1, 1));
    let s = settle(&s);
    assert_eq!(pt(&s, bears), (3, 3));
    let types = s.characteristics(bears).unwrap().types;
    assert!(types.contains(&CardType::Artifact) && types.contains(&CardType::Creature));
    assert_eq!(pt(&s, bf(&s, P0, &ORNITHOPTER)), (1, 3));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &ORNITHOPTER)), (0, 2));
}

/// The Horus Heresy I and II: control of a nonlegendary creature while the
/// Saga stays, and a card for each creature you control but don't own.
#[test]
fn the_horus_heresy_steals_and_draws() {
    let s = rich()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, MAGNUS_THE_RED])
        .hand(P0, &[THE_HORUS_HERESY])
        .build();
    let s = play(&s, P0, &THE_HORUS_HERESY, vec![]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let try_at = |targets: Vec<Target>| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(try_at(vec![obj(bf(&s, P1, &MAGNUS_THE_RED))]).is_err());
    assert!(try_at(vec![obj(bf(&s, P0, &GRIZZLY_BEARS))]).is_err());
    assert!(try_at(vec![obj(giant), obj(bf(&s, P1, &SERRA_ANGEL))]).is_err());
    assert!(try_at(vec![]).is_ok());
    let s = resolve_top(&try_at(vec![obj(giant)]).unwrap());
    assert_eq!(s.object(giant).unwrap().controller, P0);
    // Chapter II on the next turn of P0's.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    // The Saga gone, so is the control.
    let mut s = s;
    let saga = bf(&s, P0, &THE_HORUS_HERESY);
    s.object_mut(saga)
        .unwrap()
        .counters
        .insert(CounterKind::from_key("lore"), 3);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &THE_HORUS_HERESY).is_none());
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// The Horus Heresy III: you, then the opponent, each choose any creature;
/// both chosen are destroyed, even if it's the same one.
#[test]
fn the_horus_heresy_destroys_the_chosen_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HORUS_HERESY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .counters(P0, &THE_HORUS_HERESY, CounterKind::from_key("lore"), 1)
        .unknown_library(P0, 5)
        .turn(3)
        .step(Step::Upkeep)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let two = choose(&choose(&s, P0, vec![giant]), P1, vec![bears]);
    assert!(two.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(two.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(two.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let same = choose(&choose(&s, P0, vec![giant]), P1, vec![giant]);
    assert!(same.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(same.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// The Lost and the Damned: a Spawn for a land from the library or a spell
/// from the graveyard; not for either from the hand.
#[test]
fn the_lost_and_the_damned_spawns() {
    let s = rich()
        .battlefield(P0, &[THE_LOST_AND_THE_DAMNED])
        .library(P0, &[FOREST])
        .graveyard(P0, &[HELBRUTE, GRIZZLY_BEARS])
        .hand(P0, &[MOUNTAIN, RAMPANT_GROWTH])
        .build();
    let s = play_land(&s, P0, &MOUNTAIN);
    assert!(s.stack.is_empty());
    let s = cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        s = choose(&s, P0, vec![forest]);
    }
    let s = settle(&s);
    assert_eq!(tokens(&s, P0, "Spawn"), 1);
    let brute = s.find_in_graveyard(P0, &HELBRUTE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::from_pool()
    };
    let s = settle(&cast_from(&s, P0, brute, vec![], pay).unwrap());
    assert_eq!(tokens(&s, P0, "Spawn"), 2);
}

/// The Ruinous Powers: the opponent's top card may be played this turn with
/// mana of any color; casting it costs its owner its mana value in life.
#[test]
fn the_ruinous_powers_plays_the_opponents_top_card() {
    let upkeep = |card: OracleId| {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[THE_RUINOUS_POWERS, FOREST, FOREST, FOREST, FOREST])
            .battlefield(P0, &[FOREST])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P1, &[card, SHOCK])
            .unknown_library(P0, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        advance_until(&s, |s| s.turn.step == Step::PrecombatMain)
    };
    let s = upkeep(SERRA_ANGEL);
    let angel = exiled(&s, &SERRA_ANGEL);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    // A spell cast some other way does nothing.
    let other = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&forests[..2]));
    assert_eq!(other.stack.len(), 1);
    let cast = cast_from(&s, P0, angel, vec![], Payment::tap(&forests)).unwrap();
    assert_eq!(cast.stack.len(), 2);
    let s2 = resolve_top(&cast);
    assert_eq!((s2.player(P0).life, s2.player(P1).life), (20, 15));
    let s2 = resolve_top(&s2);
    assert!(s2.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // Not next turn.
    let later = advance_until(&s, |s| s.turn.number == 4 && s.priority.is_some());
    assert!(cast_from(&later, P0, angel, vec![], Payment::tap(&forests)).is_err());
    // A land is played, and nobody loses life.
    let s = upkeep(MOUNTAIN);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(s.stack.is_empty());
}

/// The Swarmlord: no commander, so no counters; a card when a creature you
/// control with a counter on it dies.
#[test]
fn the_swarmlord_draws_for_creatures_with_counters() {
    let s = rich().hand(P0, &[THE_SWARMLORD]).build();
    let s = play(&s, P0, &THE_SWARMLORD, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &THE_SWARMLORD)), (5, 5));
    let s = rich()
        .battlefield(P0, &[THE_SWARMLORD, GRIZZLY_BEARS, PINK_HORROR])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::from_key("charge"), 1)
        .counters(P1, &HILL_GIANT, CounterKind::from_key("charge"), 1)
        .hand(P1, &[MURDER, MURDER, MURDER])
        .active_player(P1)
        .build();
    let after = |player, card: &OracleId| {
        let s = play(&s, P1, &MURDER, vec![obj(bf(&s, player, card))]);
        settle(&s).player(P0).hand.len()
    };
    assert_eq!(after(P0, &GRIZZLY_BEARS), 1);
    assert_eq!(after(P0, &PINK_HORROR), 0);
    assert_eq!(after(P1, &HILL_GIANT), 0);
}

/// Trygon Prime: a counter on itself and on another attacker, which can't be
/// blocked; Trygon Prime itself still can (the ruling).
#[test]
fn trygon_prime_assaults_with_another() {
    let s = attacking()
        .battlefield(P0, &[TRYGON_PRIME, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (trygon, bears) = (bf(&s, P0, &TRYGON_PRIME), bf(&s, P0, &GRIZZLY_BEARS));
    let s = attack(&s, P0, &[trygon, bears], P1);
    let hidden = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &HILL_GIANT))],
    };
    assert!(apply(&s, hidden, &ApplyFlags::NONE).is_err());
    let both = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(pt(&both, trygon), (5, 5));
    assert_eq!(pt(&both, bears), (3, 3));
    assert!(both.cant_be_blocked(bears) && !both.cant_be_blocked(trygon));
    let alone = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(pt(&alone, trygon), (5, 5));
    assert!(!alone.cant_be_blocked(trygon));
}

/// Tyranid Harridan: a Gargoyle for each Tyranid of yours that deals combat
/// damage to a player.
#[test]
fn tyranid_harridan_makes_gargoyles() {
    let s = Scenario::new()
        .battlefield(P0, &[TYRANID_HARRIDAN, VENOMTHROPE, GRIZZLY_BEARS])
        .build();
    let attackers = [
        bf(&s, P0, &TYRANID_HARRIDAN),
        bf(&s, P0, &VENOMTHROPE),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let s = attack(&to_declare_attackers(&s), P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(tokens(&s, P0, "Tyranid Gargoyle"), 2);
}

/// Tyranid Prime: it and your other creatures have evolve.
#[test]
fn tyranid_prime_gives_evolve() {
    let s = rich()
        .battlefield(P0, &[TYRANID_PRIME, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[HILL_GIANT])
        .build();
    let s = settle(&play(&s, P0, &HILL_GIANT, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &TYRANID_PRIME)), (1, 5));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
}

/// Tzaangor Shaman: after combat damage to a player, your next instant or
/// sorcery this turn is copied, with new targets if you like.
#[test]
fn tzaangor_shaman_copies_the_next_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[TZAANGOR_SHAMAN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHOCK, SHOCK])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &TZAANGOR_SHAMAN));
    let s = resolve_top(&s);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let you = Target::Player(P1);
    let s = cast(&s, P0, &SHOCK, vec![you], Payment::tap(&lands[..1]));
    assert_eq!(s.stack.len(), 2);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![you]);
    }
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 13);
    let s = cast(&s, P0, &SHOCK, vec![you], Payment::tap(&lands[1..]));
    assert_eq!(s.stack.len(), 1, "only the next one");
}

/// Winged Hive Tyrant: flying and haste for your other creatures with any
/// counter on them.
#[test]
fn winged_hive_tyrant_lifts_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[WINGED_HIVE_TYRANT, GRIZZLY_BEARS, SISTER_REPENTIA])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::from_key("charge"), 1)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .build();
    let has = |p, c: &OracleId| {
        let id = bf(&s, p, c);
        (
            s.has_keyword(id, Keyword::Flying),
            s.has_keyword(id, Keyword::Haste),
        )
    };
    assert_eq!(has(P0, &GRIZZLY_BEARS), (true, true));
    assert_eq!(has(P0, &SISTER_REPENTIA), (false, false));
    assert_eq!(has(P1, &HILL_GIANT), (false, false));
}

/// Zoanthrope: X counters and X damage to any target as it enters, the X
/// chosen as it was cast.
#[test]
fn zoanthrope_blasts_for_x() {
    let s = rich()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ZOANTHROPE])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ZOANTHROPE,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &ZOANTHROPE)), (3, 3));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Magus Lucea Kane's mana, spent on the spell itself: the next spell with
/// {X} in its mana cost is copied with its X, and nothing after it.
#[test]
fn magus_lucea_kane_copies_the_next_x_spell() {
    let blast = |name: &str| {
        CardDefinition::instant(OracleId::new(name), name, "{X}").spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_LUCEA_KANE])
        .hand(P0, &[SHOCK])
        .card_in_hand(P0, blast("Blast"))
        .card_in_hand(P0, blast("Again"))
        .mana(P0, ManaType::Red, 1)
        .build();
    let kane = s.find_on_battlefield(P0, &MAGUS_LUCEA_KANE).unwrap();
    let index = s
        .ability_list(kane)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, kane, index, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
    // Shock has no {X}: not copied, and the ability still waits.
    let red = Payment::from_pool();
    let s = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], red);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let shoot = |s: &GameState, name: &str, x| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let action = GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1)])
            .x(x)
            .payment(Payment::from_pool())
            .build();
        act(s, action)
    };
    let s = shoot(&s, "Blast", 2);
    assert_eq!(s.stack.len(), 2, "the copying ability above it");
    let s = resolve_top(&s);
    // "You may choose new targets for the copy": the same one.
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2, "the copy");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 14, "twice 2");
    let s = shoot(&s, "Again", 0);
    assert_eq!(s.stack.len(), 1, "only the next one");
}

/// Magus Lucea Kane: an activated ability with {X} in its activation cost is
/// copied; one with another X in its cost isn't (its ruling).
#[test]
fn magus_lucea_kane_copies_the_next_x_ability() {
    let engine = CardDefinition::artifact(OracleId::new("test-engine"), "Engine", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::PayXLife],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ));
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_LUCEA_KANE])
        .permanent(P0, engine)
        .build();
    let kane = s.find_on_battlefield(P0, &MAGUS_LUCEA_KANE).unwrap();
    let engine = s.find_on_battlefield_named(P0, "Engine").unwrap();
    let index = s
        .ability_list(kane)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, kane, index, vec![], Payment::default()).unwrap();
    let s = activate_x(&s, P0, engine, 0, vec![], Payment::default(), 3).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20);
    let s = activate_x(&s, P0, engine, 1, vec![], Payment::from_pool(), 2).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Magus Lucea Kane puts a +1/+1 counter on target creature at the beginning
/// of combat on its controller's turn.
#[test]
fn magus_lucea_kane_leads_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_LUCEA_KANE, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(3));
}

/// Gives the permanent to `player`, who doesn't own it.
fn stolen(s: &GameState, id: ObjectId, player: PlayerId) -> GameState {
    let mut s = s.clone();
    s.object_mut(id).unwrap().controller = player;
    s
}

/// Assault Intercessor: "that player" is the creature's controller, not its
/// owner.
#[test]
fn assault_intercessor_punishes_the_controller_not_the_owner() {
    let s = rich()
        .battlefield(P0, &[ASSAULT_INTERCESSOR, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&bolt(&stolen(&s, bears, P1), obj(bears)));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// P0's main phase with Sen Triplets letting them play from P1's hand, and
/// the Bolt in it already cast at P1.
fn from_their_hand(other: OracleId) -> (GameState, GameState) {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[SEN_TRIPLETS, other, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ORNITHOPTER; 6])
        .library(P1, &[FOREST; 6])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let mountain = [bf(&s, P0, &MOUNTAIN)];
    let you = vec![Target::Player(P1)];
    let own = cast(&s, P0, &LIGHTNING_BOLT, you, Payment::tap(&mountain));
    let s = resolve_top(&own);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let theirs = cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).unwrap();
    (own, theirs)
}

/// Abaddon the Despoiler: "from your hand" isn't from another player's.
#[test]
fn abaddon_the_despoiler_ignores_spells_from_an_opponents_hand() {
    let (_, theirs) = from_their_hand(ABADDON_THE_DESPOILER);
    assert_eq!(theirs.player(P1).life, 17);
    assert_eq!(theirs.stack.len(), 1, "no cascade");
}

/// The Lost and the Damned: an opponent's hand is "anywhere other than your
/// hand", for a spell.
#[test]
fn the_lost_and_the_damned_counts_an_opponents_hand() {
    let (own, theirs) = from_their_hand(THE_LOST_AND_THE_DAMNED);
    assert_eq!(own.stack.len(), 1);
    assert_eq!(theirs.stack.len(), 2);
}

/// The Lost and the Damned: a land played from an opponent's hand.
#[test]
fn the_lost_and_the_damned_counts_a_land_from_an_opponents_hand() {
    let s = Scenario::new()
        .step(Step::Untap)
        .battlefield(P0, &[SEN_TRIPLETS, THE_LOST_AND_THE_DAMNED])
        .hand(P1, &[MOUNTAIN])
        .library(P0, &[ORNITHOPTER; 6])
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let land = s.find_in_hand(P1, &MOUNTAIN).unwrap();
    let s = act(&s, GameAction::play_land(P0, land).build());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(tokens(&settle(&s), P0, "Spawn"), 1);
}

/// Belisarius Cawl: only untapped artifacts and creatures pay.
#[test]
fn belisarius_cawl_taps_only_untapped_permanents() {
    let s = rich()
        .battlefield(P0, &[BELISARIUS_CAWL, SOL_RING, ORNITHOPTER, HILL_GIANT])
        .build();
    let cawl = bf(&s, P0, &BELISARIUS_CAWL);
    let (ring, thopter) = (bf(&s, P0, &SOL_RING), bf(&s, P0, &ORNITHOPTER));
    let giant = bf(&s, P0, &HILL_GIANT);
    let make = ability_index(&s, cawl, "Ultima Founding");
    let look = ability_index(&s, cawl, "Master of Machines");
    assert!(activate(&s, P0, cawl, make, vec![], tapping(&[ring, giant])).is_err());
    assert!(activate_x(&s, P0, cawl, look, vec![], tapping(&[ring]), 1).is_err());
    assert!(activate_x(&s, P0, cawl, look, vec![], tapping(&[cawl]), 1).is_err());
    let mut s = s.clone();
    s.object_mut(thopter).unwrap().tapped = true;
    assert!(activate(&s, P0, cawl, make, vec![], tapping(&[ring, thopter])).is_err());
    assert!(activate_x(&s, P0, cawl, look, vec![], tapping(&[thopter]), 1).is_err());
}

/// Be'lakor, the Dark Master: a Demon gone before the ability resolves still
/// deals damage equal to the power it last had.
#[test]
fn belakor_uses_the_last_known_power() {
    let s = rich()
        .battlefield(P0, &[BELAKOR_THE_DARK_MASTER])
        .hand(P0, &[PINK_HORROR, UNSUMMON])
        .build();
    let you = vec![Target::Player(P1)];
    let s = play(&s, P0, &PINK_HORROR, vec![]);
    let s = choose_targets(&s, P0, you.clone());
    let pink = bf(&s, P0, &PINK_HORROR);
    let s = cast(&s, P0, &UNSUMMON, vec![obj(pink)], Payment::from_pool());
    let s = settle(&choose_targets(&s, P0, you));
    assert!(s.find_in_hand(P0, &PINK_HORROR).is_some());
    assert_eq!(s.player(P1).life, 20 - 2 - 4);
}

/// Chaos Mutation: a token and a stolen creature: the player who controlled
/// it reveals. With no creature card, the library goes to the bottom.
#[test]
fn chaos_mutation_of_a_token_and_a_stolen_creature() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[CHAOS_MUTATION, DRAGON_FODDER])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .library(P1, &[SOL_RING, FOREST])
        .build();
    let s = play(&s, P0, &DRAGON_FODDER, vec![]);
    let (goblin, giant) = (a_token(&s, P0, "Goblin"), bf(&s, P0, &HILL_GIANT));
    let s = stolen(&s, giant, P1);
    let s = play(&s, P0, &CHAOS_MUTATION, vec![obj(goblin), obj(giant)]);
    assert!(s.pending.is_none());
    assert_eq!(tokens(&s, P0, "Goblin"), 1);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    exiled(&s, &HILL_GIANT);
    assert_eq!(s.player(P1).library.len(), 2);
    assert!(s.creatures_controlled_by(P1).is_empty());
}

/// Drach'Nyen: a characteristic-defining ability sets the exiled card's
/// power (the ruling); an exiled token is no card.
#[test]
fn drachnyen_counts_a_characteristic_defining_power() {
    let s = rich()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[TARMOGOYF])
        .graveyard(P1, &[FOREST, SHOCK, GRIZZLY_BEARS])
        .hand(P0, &[DRACHNYEN, DRAGON_FODDER, DIVINATION])
        .build();
    let s = play(&s, P0, &DRAGON_FODDER, vec![]);
    let goyf = bf(&s, P1, &TARMOGOYF);
    let goblin = a_token(&s, P0, "Goblin");
    let wielding = |target: ObjectId| {
        let s = play(&s, P0, &DRACHNYEN, vec![]);
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(target)]));
        let giant = bf(&s, P0, &HILL_GIANT);
        let s = use_ability(&s, P0, &DRACHNYEN, "Equip", vec![obj(giant)]).unwrap();
        let s = resolve_top(&s);
        pt(&s, giant)
    };
    // Land, instant, creature and the Dragon Fodder's sorcery.
    assert_eq!(wielding(goyf), (3 + 4, 3));
    assert_eq!(wielding(goblin), (3, 3));
}

/// Gargoyle Flock: the creature that entered needn't still be there, but it
/// entered under your control.
#[test]
fn gargoyle_flock_remembers_a_creature_that_died() {
    let s = rich()
        .battlefield(P0, &[GARGOYLE_FLOCK])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &SHOCK, vec![obj(bears)]);
    let s = through_end_step(&s);
    assert_eq!(tokens(&s, P0, "Tyranid Gargoyle"), 1);
    let s = rich()
        .active_player(P1)
        .battlefield(P1, &[GARGOYLE_FLOCK])
        .hand(P0, &[RAVENER])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_x(&s, P0, &RAVENER, vec![], 1, Payment::from_pool()));
    let flock = bf(&s, P1, &GARGOYLE_FLOCK);
    let s = choose_targets(&s, P0, vec![obj(flock), Target::Player(P1)]);
    let s = through_end_step(&settle(&s));
    assert_eq!(tokens(&s, P1, "Tyranid Gargoyle"), 0, "it was P0's");
}

/// Ghyrson Starn, Kelermorph: a permanent gone by the time the ability
/// resolves takes nothing, nor does its controller.
#[test]
fn ghyrson_starn_and_a_creature_already_dead() {
    let s = rich()
        .battlefield(P0, &[GHYRSON_STARN_KELERMORPH, PRODIGAL_SORCERER])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .permanent(P1, test_jace())
        .build();
    let tim = bf(&s, P0, &PRODIGAL_SORCERER);
    let ping = |target: ObjectId| {
        let s = activate(&s, P0, tim, 0, vec![obj(target)], Payment::from_pool()).unwrap();
        let s = resolve_top(&s);
        assert_eq!(s.stack.len(), 1);
        settle(&s)
    };
    let dead = ping(bf(&s, P1, &PRODIGAL_SORCERER));
    assert!(dead.find_in_graveyard(P1, &PRODIGAL_SORCERER).is_some());
    assert_eq!(dead.player(P1).life, 20);
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let jaced = ping(jace);
    assert!(jaced.find_on_battlefield_named(P1, "Test Jace").is_none());
    assert_eq!(jaced.player(P1).life, 20);
}

/// Lucius the Eternal: another player's Lucius you control returns under its
/// owner's control; the target is a creature your opponent controls.
#[test]
fn lucius_the_eternal_returns_under_its_owners_control() {
    let s = rich()
        .battlefield(P0, &[LUCIUS_THE_ETERNAL, HILL_GIANT])
        .hand(P0, &[MURDER, UNSUMMON])
        .build();
    let (lucius, giant) = (bf(&s, P0, &LUCIUS_THE_ETERNAL), bf(&s, P0, &HILL_GIANT));
    let s = stolen(&s, lucius, P1);
    let s = play(&s, P0, &MURDER, vec![obj(lucius)]);
    let s = resolve_top(&choose_targets(&s, P1, vec![obj(giant)]));
    exiled(&s, &LUCIUS_THE_ETERNAL);
    let s = settle(&play(&s, P0, &UNSUMMON, vec![obj(giant)]));
    assert_eq!(s.object(bf(&s, P0, &LUCIUS_THE_ETERNAL)).unwrap().owner, P0);
}

/// Magus Lucea Kane's mana paid while casting: the spell with {X} it helps
/// pay for is the next one (601.2g-i). A copied permanent spell becomes a
/// token with the same X (the rulings).
#[test]
fn magus_lucea_kane_copies_a_creature_spell_it_pays_for() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_LUCEA_KANE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[MAWLOC])
        .build();
    let kane = bf(&s, P0, &MAGUS_LUCEA_KANE);
    let pay = Payment {
        mana_sources: vec![ManaSource::new(kane, 1, None)],
        ..Payment::from_pool()
    };
    let s = cast_x(&s, P0, &MAWLOC, vec![], 2, pay);
    assert_eq!(s.stack.len(), 2, "the copying ability");
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the copy");
    let s = settle(&s);
    let mawlocs: Vec<&GameObject> = s.permanents().filter(|o| o.card.name == "Mawloc").collect();
    assert_eq!(mawlocs.len(), 2);
    assert!(mawlocs.iter().all(|o| pt(&s, o.id) == (4, 4)));
    assert_eq!(tokens(&s, P0, "Mawloc"), 1);
}

/// Magus Lucea Kane: cycling is an activated ability, with {X} in Shark
/// Typhoon's activation cost: copied, but the card is cycled once.
#[test]
fn magus_lucea_kane_copies_cycling_with_x() {
    let s = rich()
        .battlefield(P0, &[MAGUS_LUCEA_KANE])
        .hand(P0, &[SHARK_TYPHOON])
        .build();
    let kane = bf(&s, P0, &MAGUS_LUCEA_KANE);
    let s = activate(&s, P0, kane, 1, vec![], Payment::default()).unwrap();
    let shark = s.find_in_hand(P0, &SHARK_TYPHOON).unwrap();
    let i = ability_index(&s, shark, "Cycling");
    let s = activate_x(&s, P0, shark, i, vec![], Payment::from_pool(), 2).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "two draws");
    assert_eq!(tokens(&s, P0, "Shark"), 1);
}

/// Mawloc: the creature is exiled instead of dying even if Mawloc was gone
/// before the fight.
#[test]
fn mawloc_gone_before_the_fight() {
    let s = rich()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MAWLOC, UNSUMMON, MURDER])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_x(&s, P0, &MAWLOC, vec![], 1, Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let mawloc = bf(&s, P0, &MAWLOC);
    let s = settle(&play(&s, P0, &UNSUMMON, vec![obj(mawloc)]));
    assert_eq!(s.object(angel).unwrap().damage, 0);
    let s = play(&s, P0, &MURDER, vec![obj(angel)]);
    exiled(&s, &SERRA_ANGEL);
}

/// Neyam Shai Murad: with no permanent card in your graveyard, the card is
/// still returned and nothing is put onto the battlefield.
#[test]
fn neyam_shai_murad_with_nothing_to_choose() {
    let s = Scenario::new()
        .battlefield(P0, &[NEYAM_SHAI_MURAD])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let s = hit_unblocked_to_targets(&s, bf(&s, P0, &NEYAM_SHAI_MURAD));
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Ravener: attacking a planeswalker isn't attacking the opponent; and a
/// creature the opponent controls can't attack them, so nothing makes it
/// attack you.
#[test]
fn ravener_needs_the_player_attacked() {
    let s = rich()
        .battlefield(P0, &[HILL_GIANT])
        .permanent(P1, test_jace())
        .hand(P0, &[RAVENER])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let s = resolve_top(&cast_x(&s, P0, &RAVENER, vec![], 2, Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![obj(giant), Target::Player(P1)]);
    let s = to_declare_attackers_only(&resolve_top(&s));
    let at = |target| {
        let declared = vec![AttackDeclaration {
            attacker: giant,
            target,
        }];
        let action = GameAction::declare_attackers(P0, declared).build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(at(AttackTarget::Planeswalker(jace)).is_err());
    assert!(at(AttackTarget::Player(P1)).is_ok());
    let s = rich()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RAVENER])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_x(&s, P0, &RAVENER, vec![], 2, Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![obj(giant), Target::Player(P1)]);
    let s = to_declare_attackers_only(&resolve_top(&s));
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
}

/// Shadow in the Warp: a noncreature spell costs no less.
#[test]
fn shadow_in_the_warp_reduces_only_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_IN_THE_WARP])
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .build();
    assert!(try_cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()).is_err());
}

/// Sister Hospitaller: the mana value the card had in the graveyard, though
/// it entered as a copy of something else (the ruling).
#[test]
fn sister_hospitaller_counts_the_cards_mana_value() {
    let s = rich()
        .battlefield(P1, &[ORNITHOPTER])
        .graveyard(P0, &[CLONE])
        .hand(P0, &[SISTER_HOSPITALLER])
        .build();
    let s = play(&s, P0, &SISTER_HOSPITALLER, vec![]);
    let clone = s.find_in_graveyard(P0, &CLONE).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(clone)]));
    let s = choose(&s, P0, vec![bf(&s, P1, &ORNITHOPTER)]);
    assert!(s.find_on_battlefield_named(P0, "Ornithopter").is_some());
    assert_eq!(s.player(P0).life, 24);
}

/// The Horus Heresy I: the Saga gone before the ability resolves, no control
/// changes (611.2b).
#[test]
fn the_horus_heresy_gone_before_chapter_one_resolves() {
    let s = rich()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[THE_HORUS_HERESY, DISENCHANT])
        .build();
    let s = play(&s, P0, &THE_HORUS_HERESY, vec![]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose_targets(&s, P0, vec![obj(giant)]);
    let saga = bf(&s, P0, &THE_HORUS_HERESY);
    let s = settle(&play(&s, P0, &DISENCHANT, vec![obj(saga)]));
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// P0's main phase with The Ruinous Powers' card from P1's library exiled
/// and plenty of mana.
fn ruinous_main(card: OracleId, hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[THE_RUINOUS_POWERS])
        .battlefield(P0, &[FOREST; 8])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, hand)
        .library(P1, &[card, SHOCK])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    advance_until(&resolve_top(&s), |s| s.turn.step == Step::PrecombatMain)
}

/// The Ruinous Powers: the mana value on the stack, X included, even if the
/// spell has been countered by then (the ruling).
#[test]
fn the_ruinous_powers_counts_x_on_the_stack() {
    let s = ruinous_main(MAWLOC, &[COUNTERSPELL]);
    let mawloc = exiled(&s, &MAWLOC);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let action = GameAction::cast(P0, mawloc)
        .x(3)
        .payment(Payment::tap(&forests[..5]))
        .build();
    let s = act(&s, action);
    assert_eq!(s.stack.len(), 2);
    let life = |s: &GameState| (s.player(P0).life, s.player(P1).life);
    assert_eq!(life(&resolve_top(&s)), (20, 15));
    let spell = obj(spell_at(&s, 0));
    let s = cast(
        &s,
        P0,
        &COUNTERSPELL,
        vec![spell],
        Payment::tap(&islands[..2]),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &MAWLOC).is_some());
    assert_eq!(life(&s), (20, 15));
}

/// The Ruinous Powers: an adventurer card cast this way as its Adventure
/// goes on an adventure as a new object (400.7): cast again by the
/// Adventure's own permission, it isn't cast this way.
#[test]
fn the_ruinous_powers_and_an_adventure() {
    let s = ruinous_main(BRAZEN_BORROWER_PETTY_THEFT, &[]);
    let card = exiled(&s, &BRAZEN_BORROWER_PETTY_THEFT);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let theft = vec![obj(bears)];
    let s = cast_adventure(&s, P0, card, theft, Payment::tap(&forests[..2])).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    let card = exiled(&s, &BRAZEN_BORROWER_PETTY_THEFT);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast_from(&s, P0, card, vec![], Payment::tap(&islands[..3])).unwrap();
    assert_eq!(s.stack.len(), 1, "not cast this way");
}

/// The Swarmlord itself, dying with a counter on it, is one of the
/// creatures.
#[test]
fn the_swarmlord_draws_for_itself() {
    let s = rich()
        .battlefield(P0, &[THE_SWARMLORD])
        .counters(P0, &THE_SWARMLORD, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[MURDER])
        .build();
    let swarmlord = bf(&s, P0, &THE_SWARMLORD);
    let s = settle(&play(&s, P0, &MURDER, vec![obj(swarmlord)]));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Abaddon the Despoiler: a spell with {X} is judged with the X chosen
/// (202.3e).
#[test]
fn abaddon_the_despoiler_counts_the_chosen_x() {
    let s = rich()
        .battlefield(P0, &[ABADDON_THE_DESPOILER])
        .hand(P0, &[LIGHTNING_BOLT, ZOANTHROPE])
        .build();
    let s = bolt(&s, Target::Player(P1));
    let on_stack = |x| {
        let s = cast_x(&s, P0, &ZOANTHROPE, vec![], x, Payment::from_pool());
        s.stack.len()
    };
    assert_eq!(on_stack(1), 2, "mana value 3 has cascade");
    assert_eq!(on_stack(2), 1, "mana value 4 hasn't");
}

/// Magus Lucea Kane and an activated mana ability with {X} in its cost
/// (Wizard's Rockets): it's an activated ability with {X} in its activation
/// cost, so it's copied (707.10: onto the stack), and it was the next one.
#[test]
fn magus_lucea_kane_copies_a_mana_ability() {
    let rockets = CardDefinition::artifact(OracleId::new("test-rockets"), "Rockets", "{1}")
        .with_ability(Ability::mana_ability(
            vec![Cost::Mana(ManaCost::parse("{X}").unwrap()), Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Red],
                count: Amount::X,
            }),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_LUCEA_KANE])
        .permanent(P0, rockets)
        .build();
    let kane = bf(&s, P0, &MAGUS_LUCEA_KANE);
    let s = activate(&s, P0, kane, 1, vec![], Payment::default()).unwrap();
    let rockets = s.find_on_battlefield_named(P0, "Rockets").unwrap();
    let s = activate_x(&s, P0, rockets, 0, vec![], Payment::from_pool(), 2).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    let s = settle(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
}

/// The Swarmlord: were every spell a commander, two +1/+1 counters for each
/// cast from the command zone; without one, none.
#[test]
fn the_swarmlord_enters_with_counters_for_commander_casts() {
    let size = |card: CardDefinition| {
        let s = plenty(Scenario::new(), P0)
            .card_in_command_zone(P0, test_commander())
            .card_in_command_zone(P0, test_commander())
            .card_in_hand(P0, card)
            .build();
        let s = cast_test_commanders(&s, P0, 2);
        let s = play(&s, P0, &THE_SWARMLORD, vec![]);
        pt(&s, bf(&s, P0, &THE_SWARMLORD))
    };
    assert_eq!(size(registry::card(&THE_SWARMLORD).unwrap()), (5, 5));
    assert_eq!(size(with_commanders(&THE_SWARMLORD)), (9, 9));
}
