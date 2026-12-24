//! Behaviour tests for the blue Modern Horizons 2 (MH2) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::{token, token_ids};
use mtg_engine::*;

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn hand_card(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_hand(p, card).unwrap()
}

/// From the pool, discarding this card as a cost.
fn discarding(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn tokens(s: &GameState, p: PlayerId, id: &OracleId) -> Vec<ObjectId> {
    s.find_all_on_battlefield(p, id)
}

fn library_position(s: &GameState, p: PlayerId, card: &OracleId) -> usize {
    let id = find_in_library(s, p, card).expect("in the library");
    s.player(p).library.iter().position(|c| *c == id).unwrap()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Four card types (instant, sorcery, creature, land).
const FOUR_TYPES: [OracleId; 4] = [LIGHTNING_BOLT, DIVINATION, GRIZZLY_BEARS, FOREST];

// ----- Aeromoeba -----

/// "Discard a card: Switch this creature's power and toughness until end of
/// turn." Rulings: the switch applies after a later +2/+1; two switches
/// cancel out; damage already dealt may become lethal.
#[test]
fn aeromoeba_switches_its_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[AEROMOEBA])
        .hand(P0, &[OPT, SHOCK, RUSH_OF_ADRENALINE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let me = bf(&s, P0, &AEROMOEBA);
    assert!(s.has_keyword(me, Keyword::Flying));
    let i = ability_index(&s, me, "Switch");
    assert!(activate(&s, P0, me, i, vec![], Payment::default()).is_err());
    let switch = |s: &GameState, card: &OracleId| {
        let pay = discarding(hand_card(s, P0, card));
        resolve_top(&activate(s, P0, me, i, vec![], pay).unwrap())
    };
    let once = switch(&s, &OPT);
    assert_eq!(pt(&once, me), (4, 2));
    let pumped = play(&once, P0, &RUSH_OF_ADRENALINE, obj(me));
    assert_eq!(pt(&pumped, me), (5, 4), "2/4, then 4/5, then switched");
    let twice = switch(&once, &SHOCK);
    assert_eq!(pt(&twice, me), (2, 4));
    // Two damage on the 2/4, then the switch.
    let shocked = play(&s, P0, &SHOCK, obj(me));
    assert!(shocked.find_on_battlefield(P0, &AEROMOEBA).is_some());
    let dead = switch(&shocked, &OPT);
    assert!(dead.find_in_graveyard(P0, &AEROMOEBA).is_some());
}

// ----- Burdened Aerialist -----

/// "Whenever you sacrifice a token, this creature gains flying until end of
/// turn": the Treasure it makes, but not a card.
#[test]
fn burdened_aerialist_flies_when_a_token_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[PARCEL_MYR])
        .hand(P0, &[BURDENED_AERIALIST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &BURDENED_AERIALIST, vec![]));
    let me = bf(&s, P0, &BURDENED_AERIALIST);
    let treasure = tokens(&s, P0, &token_ids::TREASURE);
    assert_eq!(treasure.len(), 1);
    // A sacrificed card doesn't trigger it.
    let card = use_ability(&s, P0, &PARCEL_MYR, "Draw a card", vec![]).unwrap();
    assert_eq!(card.stack.len(), 1);
    let s = activate_for_mana(&s, P0, treasure[0], 0, Payment::default(), ManaType::Red).unwrap();
    assert!(!s.has_keyword(me, Keyword::Flying), "still on the stack");
    let s = resolve_top(&s);
    assert!(s.has_keyword(me, Keyword::Flying));
}

// ----- Dress Down -----

/// "Creatures lose all abilities": every creature, but not one an effect
/// grants later (ruling). It draws, and goes at the end step.
#[test]
fn dress_down_strips_every_creature_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DRESS_DOWN, JUMP])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let (mine, theirs) = (bf(&s, P0, &SERRA_ANGEL), bf(&s, P1, &SERRA_ANGEL));
    let s = resolve_stack(&play(&s, P0, &DRESS_DOWN, vec![]));
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
    for id in [mine, theirs] {
        assert!(!s.has_keyword(id, Keyword::Flying));
        assert!(!s.has_keyword(id, Keyword::Vigilance));
        assert_eq!(pt(&s, id), (4, 4));
    }
    let s = play(&s, P0, &JUMP, obj(mine));
    assert!(s.has_keyword(mine, Keyword::Flying), "granted later");
    assert!(!s.has_keyword(mine, Keyword::Vigilance));
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &DRESS_DOWN).is_some());
    assert!(s.has_keyword(theirs, Keyword::Flying));
}

/// Flash, and "at the beginning of the end step": an opponent's too. Under
/// it an entering creature's own ability doesn't trigger.
#[test]
fn dress_down_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DRESS_DOWN])
        .hand(P1, &[MULLDRIFTER])
        .library(P0, &[ISLAND])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Blue, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &DRESS_DOWN, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    let s = play(&s, P1, &MULLDRIFTER, vec![]);
    assert!(s.stack.is_empty(), "it has no abilities as it enters");
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P0, &DRESS_DOWN).is_some());
}

/// Ruling: Dress Down made a creature loses its own abilities with the rest,
/// the one that would sacrifice it included, and still strips the others.
#[test]
fn dress_down_as_a_creature_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[DRESS_DOWN, OPALESCENCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let me = bf(&s, P0, &DRESS_DOWN);
    assert_eq!(pt(&s, me), (2, 2));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &DRESS_DOWN).is_some());
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(!s.has_keyword(angel, Keyword::Flying));
}

// ----- Etherium Spinner -----

/// "Whenever you cast a spell with mana value 4 or greater": {X} is the X
/// chosen (ruling).
#[test]
fn etherium_spinner_counts_the_chosen_x() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHERIUM_SPINNER])
        .hand(P0, &[SWEEP_THE_SKIES])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let with = |x| cast_x(&s, P0, &SWEEP_THE_SKIES, vec![], x, Payment::from_pool());
    assert_eq!(with(1).stack.len(), 1, "mana value 3");
    let s = with(2);
    assert_eq!(s.stack.len(), 2, "mana value 4");
    let s = resolve_top(&s);
    let thopter = tokens(&s, P0, &token_ids::THOPTER_1_1_COLORLESS);
    assert_eq!(thopter.len(), 1);
    assert!(s.has_keyword(thopter[0], Keyword::Flying));
    assert_eq!(pt(&s, thopter[0]), (1, 1));
}

// ----- Filigree Attendant -----

/// Its power counts your artifacts (itself included), in every zone
/// (ruling).
#[test]
fn filigree_attendant_counts_artifacts_everywhere() {
    let s = Scenario::new()
        .battlefield(P0, &[FILIGREE_ATTENDANT, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[FILIGREE_ATTENDANT])
        .graveyard(P0, &[FILIGREE_ATTENDANT])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &FILIGREE_ATTENDANT)), (2, 3));
    let elsewhere = [
        hand_card(&s, P0, &FILIGREE_ATTENDANT),
        s.find_in_graveyard(P0, &FILIGREE_ATTENDANT).unwrap(),
    ];
    for id in elsewhere {
        assert_eq!(s.characteristics(id).unwrap().power, Some(2));
    }
}

// ----- Floodhound, Hard Evidence -----

#[test]
fn floodhound_and_hard_evidence_investigate() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOODHOUND])
        .hand(P0, &[HARD_EVIDENCE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &FLOODHOUND, "Investigate", vec![]).unwrap());
    assert!(tapped(&s, bf(&s, P0, &FLOODHOUND)));
    assert_eq!(tokens(&s, P0, &token_ids::CLUE).len(), 1);
    let s = play(&s, P0, &HARD_EVIDENCE, vec![]);
    assert_eq!(tokens(&s, P0, &token_ids::CLUE).len(), 2);
    let crab = bf(&s, P0, &token_ids::CRAB);
    assert_eq!(pt(&s, crab), (0, 3));
    let c = s.characteristics(crab).unwrap();
    assert!(c.has_subtype("Crab") && c.colors == [Color::Blue]);
}

// ----- Foul Watcher -----

/// Surveil 1, and +1/+0 with delirium (here the surveilled card's type is
/// the fourth).
#[test]
fn foul_watcher_surveils_and_grows_with_delirium() {
    let s = Scenario::new()
        .hand(P0, &[FOUL_WATCHER])
        .graveyard(P0, &FOUR_TYPES[..3])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_stack(&play(&s, P0, &FOUL_WATCHER, vec![]));
    let me = bf(&s, P0, &FOUL_WATCHER);
    assert_eq!(pt(&s, me), (1, 2), "three types");
    let top = s.player(P0).library[0];
    let kept = keep_all(&s);
    assert_eq!(pt(&kept, me), (1, 2));
    let s = choose(&s, P0, vec![top]);
    assert_eq!(pt(&s, me), (2, 2));
    assert!(s.has_keyword(me, Keyword::Flying));
}

// ----- Fractured Sanity -----

/// Fourteen cards, or four when it's cycled, before the draw (ruling).
#[test]
fn fractured_sanity_mills_fourteen_or_four() {
    let s = Scenario::new()
        .hand(P0, &[FRACTURED_SANITY])
        .library(P0, &[ISLAND])
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let left = |s: &GameState| (s.player(P0).library.len(), s.player(P1).library.len());
    assert_eq!(left(&play(&s, P0, &FRACTURED_SANITY, vec![])), (1, 6));
    let s = cycle(&s, P0, &FRACTURED_SANITY);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(left(&s), (1, 16), "milled before the draw");
    let s = resolve_top(&s);
    assert_eq!(left(&s), (0, 16));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Ghost-Lit Drifter -----

/// "Another target creature gains flying", and channelled "X target
/// creatures".
#[test]
fn ghost_lit_drifter_lifts_one_or_x() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOST_LIT_DRIFTER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GHOST_LIT_DRIFTER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let (me, bears) = (bf(&s, P0, &GHOST_LIT_DRIFTER), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let text = "Another target creature";
    assert!(use_ability(&s, P0, &GHOST_LIT_DRIFTER, text, obj(me)).is_err());
    let one = resolve_top(&use_ability(&s, P0, &GHOST_LIT_DRIFTER, text, obj(giant)).unwrap());
    assert!(one.has_keyword(giant, Keyword::Flying) && !one.has_keyword(bears, Keyword::Flying));
    let card = hand_card(&s, P0, &GHOST_LIT_DRIFTER);
    let i = ability_index(&s, card, "Channel");
    let channel = |targets: &[ObjectId], x| {
        let targets = targets.iter().map(|t| Target::Object(*t)).collect();
        activate_x(&s, P0, card, i, targets, Payment::from_pool(), x)
    };
    assert!(channel(&[bears], 2).is_err(), "exactly X");
    assert!(channel(&[bears, bears], 2).is_err(), "different creatures");
    let two = channel(&[bears, giant], 2).unwrap();
    assert!(two.find_in_graveyard(P0, &GHOST_LIT_DRIFTER).is_some());
    let two = resolve_top(&two);
    assert!(
        [bears, giant]
            .iter()
            .all(|c| two.has_keyword(*c, Keyword::Flying))
    );
}

// ----- Inevitable Betrayal -----

/// Its last counter just removed, on P0's upkeep.
fn betrayal_ready() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[INEVITABLE_BETRAYAL])
        .library(P0, &[ISLAND; 10])
        .library(
            P1,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, SERRA_ANGEL, OPT],
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = hand_card(&s, P0, &INEVITABLE_BETRAYAL);
    // No mana cost: it can't be cast from the hand (118.6).
    let at = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, card, at, Payment::from_pool()).is_err());
    let mut s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    for left in [2, 1, 0] {
        let turn = s.turn.number;
        s = advance_until(&s, |s| s.turn.number > turn && !s.stack.is_empty());
        assert_eq!(s.turn.active_player, P0, "only its owner's upkeeps");
        s = resolve_top(&s);
        let card = exiled(&s, &INEVITABLE_BETRAYAL);
        assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), left);
    }
    assert_eq!(s.stack.len(), 1, "the last counter was removed");
    resolve_top(&s)
}

/// Suspended, then cast free: a creature card from the opponent's library
/// enters under your control.
#[test]
fn inevitable_betrayal_takes_a_creature_from_their_library() {
    let s = betrayal_ready();
    let card = exiled(&s, &INEVITABLE_BETRAYAL);
    let at = vec![Target::Player(P1)];
    let s = resolve_top(&cast_from(&s, P0, card, at, free()).unwrap());
    let angel = find_in_library(&s, P1, &SERRA_ANGEL).unwrap();
    let opt = find_in_library(&s, P1, &OPT).unwrap();
    let not_a_creature = GameAction::ChooseObjects {
        player: P0,
        objects: vec![opt],
    };
    assert!(apply(&s, not_a_creature, &ApplyFlags::NONE).is_err());
    // Finding nothing is allowed (ruling).
    let none = choose(&s, P0, vec![]);
    assert!(find_in_library(&none, P1, &SERRA_ANGEL).is_some());
    let s = choose(&s, P0, vec![angel]);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().owner, P1);
}

/// Ruling: not cast, it stays exiled, no longer suspended.
#[test]
fn inevitable_betrayal_not_cast_stays_exiled() {
    let s = option(&betrayal_ready(), P0, 0);
    let card = exiled(&s, &INEVITABLE_BETRAYAL);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let suspended = s.objects_matching(&ObjectFilter::suspended(), P0, None);
    assert!(!suspended.contains(&card));
}

// ----- Junk Winder -----

/// Affinity for tokens, and each token entering holds down a nonland
/// permanent an opponent controls.
#[test]
fn junk_winder_costs_less_and_holds_permanents_down() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .permanent(P0, token(&token_ids::CLUE).unwrap())
        .permanent(P0, token(&token_ids::SQUIRREL).unwrap())
        .permanent(P1, token(&token_ids::CLUE).unwrap())
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .hand(P0, &[JUNK_WINDER, HARD_EVIDENCE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 6)
        .build();
    // Two tokens of yours: {3}{U}{U}, leaving one mana.
    let s = play(&s, P0, &JUNK_WINDER, vec![]);
    assert!(s.stack.is_empty(), "it isn't a token");
    let s = play(&s, P0, &HARD_EVIDENCE, vec![]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    let clue = bf(&s, P1, &token_ids::CLUE);
    let at = |t: ObjectId| GameAction::ChooseTargets {
        player: P0,
        targets: obj(t),
    };
    assert!(apply(&s, at(forest), &ApplyFlags::NONE).is_err(), "a land");
    let s = act(&act(&s, at(angel)), at(clue));
    assert_eq!(s.stack.len(), 2, "one for each token");
    let s = resolve_stack(&s);
    assert!(tapped(&s, angel) && tapped(&s, clue) && !tapped(&s, forest));
    let next = |s: &GameState| {
        let turn = s.turn.number;
        advance_until(s, |s| s.turn.number > turn && s.turn.step == Step::Upkeep)
    };
    let s = next(&s);
    assert!(tapped(&s, angel) && tapped(&s, clue));
    let s = next(&next(&s));
    assert!(
        !tapped(&s, angel) && !tapped(&s, clue),
        "the untap step after"
    );
}

/// Without enough tokens the reduced cost isn't paid.
#[test]
fn junk_winder_needs_the_rest_of_its_cost() {
    let with = |mana| {
        Scenario::new()
            .permanent(P0, token(&token_ids::CLUE).unwrap())
            .permanent(P0, token(&token_ids::SQUIRREL).unwrap())
            .hand(P0, &[JUNK_WINDER])
            .mana(P0, ManaType::Blue, mana)
            .build()
    };
    let cast = |s: &GameState| try_cast(s, P0, &JUNK_WINDER, vec![], Payment::from_pool());
    assert!(cast(&with(4)).is_err());
    assert!(cast(&with(5)).is_ok());
}

// ----- Lose Focus -----

/// Replicated once: two counterspells, each asking for {2}; the copies are
/// made though the original has left the stack (ruling).
#[test]
fn lose_focus_replicated_asks_twice() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[LOSE_FOCUS])
        .hand(P1, &[HILL_GIANT, COUNTERSPELL])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 4)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let giant = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let replicated = |times| Payment {
        additional: vec![AdditionalCost::Replicate { instance: 0, times }],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &LOSE_FOCUS, obj(giant), replicated(2)).is_err());
    let s = cast(&s, P0, &LOSE_FOCUS, obj(giant), replicated(1));
    assert_eq!(s.stack.len(), 3, "the giant, Lose Focus, its replicate");
    let two_asked = |s: &GameState| {
        // The copy, with the same target.
        let s = resolve_top(s);
        match s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, obj(giant)),
            _ => s,
        }
    };
    let asked = resolve_top(&two_asked(&s));
    let paid = pay(&asked, P1, Some(Payment::from_pool()));
    let asked = resolve_top(&paid);
    // One mana is left: it can't pay again.
    let done = match asked.pending {
        Some(_) => pay(&asked, P1, None),
        None => asked,
    };
    assert!(done.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // The original countered in response to the replicate trigger.
    let original = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &COUNTERSPELL, obj(original), Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &LOSE_FOCUS).is_some());
    let s = resolve_top(&two_asked(&s));
    let s = match s.pending {
        Some(_) => pay(&s, P1, None),
        None => s,
    };
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Lucid Dreams -----

/// An artifact creature counts twice; Lucid Dreams itself, still on the
/// stack, not at all (rulings).
#[test]
fn lucid_dreams_counts_card_types() {
    let with = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[LUCID_DREAMS])
            .graveyard(P0, graveyard)
            .graveyard(P1, &[DIVINATION])
            .library(P0, &[ISLAND; 6])
            .mana(P0, ManaType::Blue, 5)
            .build();
        play(&s, P0, &LUCID_DREAMS, vec![]).player(P0).hand.len()
    };
    assert_eq!(with(&[]), 0);
    assert_eq!(with(&[PARCEL_MYR, GRIZZLY_BEARS, FOREST, ISLAND]), 3);
}

// ----- Mental Journey, Step Through -----

#[test]
fn mental_journey_draws_three_or_finds_a_basic() {
    let s = Scenario::new()
        .hand(P0, &[MENTAL_JOURNEY])
        .library(P0, &[OPT, DRYAD_ARBOR, SHOCK, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let drew = play(&s, P0, &MENTAL_JOURNEY, vec![]);
    assert_eq!(drew.player(P0).hand.len(), 3);
    let card = hand_card(&s, P0, &MENTAL_JOURNEY);
    let i = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let arbor = find_in_library(&s, P0, &DRYAD_ARBOR).unwrap();
    let nonbasic = GameAction::ChooseObjects {
        player: P0,
        objects: vec![arbor],
    };
    assert!(apply(&s, nonbasic, &ApplyFlags::NONE).is_err());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "no draw");
}

/// "Return two target creatures to their owners' hands", and Wizardcycling
/// finds any Wizard card.
#[test]
fn step_through_returns_two_or_finds_a_wizard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[STEP_THROUGH])
        .library(P0, &[MERFOLK_OF_THE_PEARL_TRIDENT, RAVING_VISIONARY])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    assert!(try_cast(&s, P0, &STEP_THROUGH, obj(bears), Payment::from_pool()).is_err());
    let both = vec![Target::Object(bears), Target::Object(giant)];
    let bounced = play(&s, P0, &STEP_THROUGH, both);
    assert!(bounced.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(bounced.find_in_hand(P1, &HILL_GIANT).is_some());
    let card = hand_card(&s, P0, &STEP_THROUGH);
    let i = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let no_wizard = GameAction::ChooseObjects {
        player: P0,
        objects: vec![find_in_library(&s, P0, &MERFOLK_OF_THE_PEARL_TRIDENT).unwrap()],
    };
    assert!(apply(&s, no_wizard, &ApplyFlags::NONE).is_err());
    let wizard = find_in_library(&s, P0, &RAVING_VISIONARY).unwrap();
    let s = choose(&s, P0, vec![wizard]);
    assert!(s.find_in_hand(P0, &RAVING_VISIONARY).is_some());
}

// ----- Murktide Regent -----

/// Delve pays only its generic mana (ruling: five cards at most); it enters
/// with a counter for each instant and sorcery card it exiled, and gets one
/// for each that leaves your graveyard, not another's.
#[test]
fn murktide_regent_counts_what_it_delved() {
    let s = Scenario::new()
        .hand(P0, &[MURKTIDE_REGENT])
        .graveyard(
            P0,
            &[
                LIGHTNING_BOLT,
                DIVINATION,
                GRIZZLY_BEARS,
                FOREST,
                OPT,
                SHOCK,
                DIVINATION,
                HILL_GIANT,
            ],
        )
        .graveyard(P1, &[OPT, OPT])
        .battlefield(P1, &[TORMODS_CRYPT, TORMODS_CRYPT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = hand_card(&s, P0, &MURKTIDE_REGENT);
    let graveyard = s.player(P0).graveyard.clone();
    let delving = |n: usize| {
        let pay = Payment {
            additional: vec![AdditionalCost::Delve(graveyard[..n].to_vec())],
            ..Payment::from_pool()
        };
        cast_from(&s, P0, card, vec![], pay)
    };
    assert!(delving(6).is_err() && delving(4).is_err());
    let s = delving(5).unwrap();
    assert_eq!(s.stack.len(), 1, "not on the battlefield as they left");
    let c = s.characteristics(spell_at(&s, 0)).unwrap();
    assert_eq!(c.mana_value(), 7);
    let s = resolve_top(&s);
    let me = bf(&s, P0, &MURKTIDE_REGENT);
    assert_eq!(plus_counters(&s, me), 3, "Bolt, Divination, Opt");
    assert_eq!(pt(&s, me), (6, 6));
    assert!(s.has_keyword(me, Keyword::Flying));
    // Shock, Divination and Hill Giant leave at once.
    let s = act(&s, GameAction::pass(P0));
    let crypts = s.find_all_on_battlefield(P1, &TORMODS_CRYPT);
    let exile = |s: &GameState, crypt: ObjectId, p: PlayerId| {
        let i = ability_index(s, crypt, "Exile");
        activate(s, P1, crypt, i, vec![Target::Player(p)], Payment::default()).unwrap()
    };
    let s = resolve_top(&exile(&s, crypts[0], P0));
    assert_eq!(s.stack.len(), 2, "one for each card");
    let s = resolve_stack(&s);
    assert_eq!(plus_counters(&s, me), 5);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&exile(&s, crypts[1], P1));
    assert!(s.player(P1).graveyard.is_empty() && s.stack.is_empty());
}

/// Cast without delving, it has no counters; a second Regent delving feeds
/// the first.
#[test]
fn murktide_regent_sees_another_one_delve() {
    let s = Scenario::new()
        .battlefield(P0, &[MURKTIDE_REGENT])
        .hand(P0, &[MURKTIDE_REGENT])
        .graveyard(P0, &[OPT, SHOCK, FOREST])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let me = bf(&s, P0, &MURKTIDE_REGENT);
    let second = |s: &GameState| {
        let all = s.find_all_on_battlefield(P0, &MURKTIDE_REGENT);
        *all.iter().find(|id| **id != me).unwrap()
    };
    let plain = play(&s, P0, &MURKTIDE_REGENT, vec![]);
    assert_eq!(plus_counters(&plain, second(&plain)), 0);
    let delve = Payment {
        additional: vec![AdditionalCost::Delve(s.player(P0).graveyard.clone())],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, &MURKTIDE_REGENT, vec![], delve));
    assert_eq!(plus_counters(&s, me), 2);
    assert_eq!(plus_counters(&s, second(&s)), 2);
}

// ----- Mystic Redaction -----

/// Scry 1 each upkeep of yours; two cards milled for each discard, also in
/// the cleanup step (ruling: players get priority and another cleanup
/// follows).
#[test]
fn mystic_redaction_scries_and_mills() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[MYSTIC_REDACTION]), P0);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_REDACTION, AEROMOEBA])
        .hand(P0, &[OPT])
        .unknown_library(P1, 10)
        .build();
    let me = bf(&s, P0, &AEROMOEBA);
    let i = ability_index(&s, me, "Switch");
    let pay = discarding(hand_card(&s, P0, &OPT));
    let s = activate(&s, P0, me, i, vec![], pay).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_top(&s).player(P1).library.len(), 8);
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_REDACTION])
        .hand(P0, &[OPT; 9])
        .unknown_library(P1, 10)
        .step(Step::End)
        .build();
    let s = act(&act(&s, GameAction::pass(P0)), GameAction::pass(P1));
    let discarded = s.player(P0).hand[..2].to_vec();
    let s = choose(&s, P0, discarded);
    assert_eq!((s.turn.step, s.stack.len()), (Step::Cleanup, 2));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).library.len(), 6);
    assert_eq!(s.turn.active_player, P0, "still P0's turn");
}

// ----- Parcel Myr -----

/// A Clue that isn't a token.
#[test]
fn parcel_myr_is_a_clue_that_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[PARCEL_MYR])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let c = s.characteristics(bf(&s, P0, &PARCEL_MYR)).unwrap();
    assert!(c.has_subtype("Clue") && c.has_subtype("Myr") && !c.is_token);
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    let s = use_ability(&s, P0, &PARCEL_MYR, "Draw a card", vec![]).unwrap();
    assert!(s.find_in_graveyard(P0, &PARCEL_MYR).is_some(), "a cost");
    assert!(resolve_top(&s).find_in_hand(P0, &ISLAND).is_some());
}

// ----- Phantasmal Dreadmaw -----

/// Sacrificed before the spell that targeted it resolves, also when that
/// spell is countered (ruling), whoever controls it.
#[test]
fn phantasmal_dreadmaw_is_sacrificed_when_targeted() {
    for spell in [GIANT_GROWTH, SHOCK] {
        let s = plenty(
            Scenario::new()
                .battlefield(P0, &[PHANTASMAL_DREADMAW])
                .hand(P0, &[spell.clone(), COUNTERSPELL]),
            P0,
        )
        .build();
        let me = bf(&s, P0, &PHANTASMAL_DREADMAW);
        assert!(s.has_keyword(me, Keyword::Trample));
        let s = cast(&s, P0, &spell, obj(me), Payment::from_pool());
        assert_eq!(s.stack.len(), 2);
        let gone = resolve_top(&s);
        assert!(gone.find_in_graveyard(P0, &PHANTASMAL_DREADMAW).is_some());
        assert!(resolve_top(&gone).stack.is_empty());
        let at = obj(spell_at(&s, 0));
        let s = cast(&s, P0, &COUNTERSPELL, at, Payment::from_pool());
        let s = resolve_stack(&s);
        assert!(s.find_in_graveyard(P0, &PHANTASMAL_DREADMAW).is_some());
    }
}

// ----- Raving Visionary -----

#[test]
fn raving_visionary_loots_and_draws_with_delirium() {
    let board = |types: usize| {
        Scenario::new()
            .battlefield(P0, &[RAVING_VISIONARY])
            .graveyard(P0, &FOUR_TYPES[..types])
            .hand(P0, &[OPT])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let delirium = |s: &GameState| use_ability(s, P0, &RAVING_VISIONARY, "Delirium", vec![]);
    assert!(delirium(&board(3)).is_err());
    let drew = resolve_top(&delirium(&board(4)).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 2);
    let s = board(0);
    let s = resolve_top(&use_ability(&s, P0, &RAVING_VISIONARY, "then discard", vec![]).unwrap());
    let opt = hand_card(&s, P0, &OPT);
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Recalibrate -----

/// The card is drawn only if you've discarded this turn (not an opponent).
#[test]
fn recalibrate_draws_after_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[AEROMOEBA])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RECALIBRATE, OPT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let plain = play(&s, P0, &RECALIBRATE, obj(giant));
    assert!(plain.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(plain.find_in_hand(P0, &ISLAND).is_none());
    let me = bf(&s, P0, &AEROMOEBA);
    let i = ability_index(&s, me, "Switch");
    let pay = discarding(hand_card(&s, P0, &OPT));
    let s = resolve_top(&activate(&s, P0, me, i, vec![], pay).unwrap());
    let s = play(&s, P0, &RECALIBRATE, obj(giant));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Rise and Shine -----

fn rise_board() -> GameState {
    Scenario::new()
        .battlefield(P0, &[SOL_RING, MIND_STONE, ORNITHOPTER])
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[RISE_AND_SHINE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 6)
        .build()
}

/// One target: a 0/0 artifact creature with four +1/+1 counters, for good,
/// still what it was.
#[test]
fn rise_and_shine_animates_one_artifact() {
    let s = rise_board();
    let ring = bf(&s, P0, &SOL_RING);
    for refused in [bf(&s, P0, &ORNITHOPTER), bf(&s, P1, &SOL_RING)] {
        let r = try_cast(&s, P0, &RISE_AND_SHINE, obj(refused), Payment::from_pool());
        assert!(r.is_err());
    }
    let s = play(&s, P0, &RISE_AND_SHINE, obj(ring));
    let turn = s.turn.number;
    let s = advance_until(&s, |s| s.turn.number > turn);
    let c = s.characteristics(ring).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert_eq!((pt(&s, ring), plus_counters(&s, ring)), ((4, 4), 4));
    assert!(!c.abilities.is_empty(), "it still taps for mana");
    let stone = bf(&s, P0, &MIND_STONE);
    assert!(
        !s.characteristics(stone)
            .unwrap()
            .has_type(CardType::Creature)
    );
}

/// Overloaded: each noncreature artifact you control, not the one that
/// already was a creature, which gets no counters.
#[test]
fn rise_and_shine_overloaded_animates_each() {
    let s = rise_board();
    let overload = Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &RISE_AND_SHINE, vec![], overload));
    for card in [&SOL_RING, &MIND_STONE] {
        assert_eq!(pt(&s, bf(&s, P0, card)), (4, 4));
    }
    let thopter = bf(&s, P0, &ORNITHOPTER);
    assert_eq!((pt(&s, thopter), plus_counters(&s, thopter)), ((0, 2), 0));
    let theirs = bf(&s, P1, &SOL_RING);
    let c = s.characteristics(theirs).unwrap();
    assert!(!c.has_type(CardType::Creature) && plus_counters(&s, theirs) == 0);
}

// ----- Rishadan Dockhand -----

#[test]
fn rishadan_dockhand_taps_a_land_and_walks_islands() {
    let s = Scenario::new()
        .battlefield(P0, &[RISHADAN_DOCKHAND])
        .battlefield(P1, &[ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let (me, island) = (bf(&s, P0, &RISHADAN_DOCKHAND), bf(&s, P1, &ISLAND));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let tap = |t| use_ability(&s, P0, &RISHADAN_DOCKHAND, "Tap target land", obj(t));
    assert!(tap(bears).is_err());
    assert!(tapped(&resolve_top(&tap(island).unwrap()), island));
    let s = attack(&to_declare_attackers(&s), P0, &[me], P1);
    let unblocked = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    if unblocked.turn.step != Step::EndOfCombat {
        assert!(try_declare_blocks(&unblocked, P1, &[(bears, me)]).is_err());
    }
}

// ----- Said // Done -----

/// Two halves: Said at sorcery speed, Done at instant speed; the card's
/// mana value is 7 off the stack and the half's on it (rulings).
#[test]
fn said_done_casts_either_half() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SAID_DONE])
        .graveyard(P0, &[OPT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let card = hand_card(&s, P0, &SAID_DONE);
    assert_eq!(s.characteristics(card).unwrap().mana_value(), 7);
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    assert!(try_cast_half(&s, P0, card, SplitHalf::Left, obj(opt), 0).is_err());
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let both = vec![Target::Object(giant), Target::Object(bears)];
    let s = try_cast_half(&s, P0, card, SplitHalf::Right, both, 0).unwrap();
    let spell = s.characteristics(spell_at(&s, 0)).unwrap();
    assert_eq!((spell.name.as_str(), spell.mana_value()), ("Done", 4));
    let s = resolve_top(&s);
    assert!(tapped(&s, giant) && tapped(&s, bears));
    let next = |s: &GameState| {
        advance_until(s, |n| {
            n.turn.number > s.turn.number && n.turn.step == Step::Upkeep
        })
    };
    let s = next(&next(&s));
    assert_eq!(s.turn.active_player, P1);
    assert!(tapped(&s, giant) && tapped(&s, bears));

    let s = Scenario::new()
        .hand(P0, &[SAID_DONE])
        .graveyard(P0, &[OPT, GRIZZLY_BEARS])
        .graveyard(P1, &[OPT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = hand_card(&s, P0, &SAID_DONE);
    let refused = [
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_in_graveyard(P1, &OPT).unwrap(),
    ];
    for r in refused {
        assert!(try_cast_half(&s, P0, card, SplitHalf::Left, obj(r), 0).is_err());
    }
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let s = resolve_top(&cast_first_half(&s, P0, &SAID_DONE, obj(opt)));
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

// ----- Scuttletide -----

/// The Crab enters with delirium already counting the discarded card
/// (ruling: it's a cost).
#[test]
fn scuttletide_makes_crabs_and_pumps_them() {
    let s = Scenario::new()
        .battlefield(P0, &[SCUTTLETIDE])
        .permanent(P1, token(&token_ids::CRAB).unwrap())
        .graveyard(P0, &FOUR_TYPES[..3])
        .hand(P0, &[OPT, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let me = bf(&s, P0, &SCUTTLETIDE);
    let i = ability_index(&s, me, "Discard a card");
    let with = |s: &GameState, card: &OracleId| {
        let pay = discarding(hand_card(s, P0, card));
        let s = activate(s, P0, me, i, vec![], pay).unwrap();
        assert!(s.find_in_graveyard(P0, card).is_some());
        resolve_top(&s)
    };
    let s = with(&s, &OPT);
    let crab = bf(&s, P0, &token_ids::CRAB);
    assert_eq!(pt(&s, crab), (0, 3), "three types");
    let s = with(&s, &FOREST);
    let crabs = tokens(&s, P0, &token_ids::CRAB);
    assert_eq!(crabs.len(), 2);
    assert!(crabs.iter().all(|c| pt(&s, *c) == (1, 4)));
    assert_eq!(pt(&s, bf(&s, P1, &token_ids::CRAB)), (0, 3), "not theirs");
}

// ----- Shattered Ego -----

fn shattered(library: usize, hand: &[OracleId]) -> GameState {
    plenty(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
            .attached(P0, &SHATTERED_EGO, P1, &HILL_GIANT)
            .library(P1, &vec![FOREST; library])
            .library(P0, &[ISLAND, ISLAND])
            .hand(P0, hand),
        P0,
    )
    .build()
}

/// Third from the top, or on the bottom of a library of two or fewer
/// (ruling); the Aura goes to the graveyard after.
#[test]
fn shattered_ego_tucks_the_creature() {
    for (library, position) in [(5, 2), (2, 2), (1, 1), (0, 0)] {
        let s = shattered(library, &[]);
        assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (0, 3));
        let s = use_ability(&s, P0, &SHATTERED_EGO, "third from the top", vec![]).unwrap();
        let s = resolve_top(&s);
        assert_eq!(library_position(&s, P1, &HILL_GIANT), position);
        assert!(s.find_in_graveyard(P0, &SHATTERED_EGO).is_some());
    }
}

/// Ruling: the creature is put there even if Shattered Ego has left the
/// battlefield by then.
#[test]
fn shattered_ego_tucks_it_after_leaving() {
    let s = shattered(5, &[DISENCHANT]);
    let s = use_ability(&s, P0, &SHATTERED_EGO, "third from the top", vec![]).unwrap();
    let ego = obj(bf(&s, P0, &SHATTERED_EGO));
    let s = resolve_top(&cast(&s, P0, &DISENCHANT, ego, Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &SHATTERED_EGO).is_none());
    let s = resolve_top(&s);
    assert_eq!(library_position(&s, P1, &HILL_GIANT), 2);
}

/// Moved to another creature in response, that one goes: "enchanted creature"
/// is the one it enchants as the ability resolves (608.2h, the first ruling;
/// Dreadful Apathy's rulings say so of the same words).
#[test]
fn shattered_ego_tucks_the_creature_it_moved_to() {
    let s = shattered(5, &[AURA_FINESSE]);
    let s = use_ability(&s, P0, &SHATTERED_EGO, "third from the top", vec![]).unwrap();
    let move_it = vec![
        Target::Object(bf(&s, P0, &SHATTERED_EGO)),
        Target::Object(bf(&s, P1, &GRIZZLY_BEARS)),
    ];
    let s = resolve_top(&cast(&s, P0, &AURA_FINESSE, move_it, Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(library_position(&s, P1, &GRIZZLY_BEARS), 2);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- So Shiny -----

/// Its trigger needs a token as it enters and as it resolves (ruling); the
/// creature doesn't untap.
#[test]
fn so_shiny_taps_and_scries_with_a_token() {
    let cast_it = |token_too: bool| {
        let mut s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SO_SHINY])
            .library(P0, &[ISLAND; 5])
            .library(P1, &[FOREST; 5])
            .mana(P0, ManaType::Blue, 5);
        if token_too {
            s = s.permanent(P0, token(&token_ids::CLUE).unwrap());
        }
        let s = s.build();
        let giant = bf(&s, P1, &HILL_GIANT);
        (play(&s, P0, &SO_SHINY, obj(giant)), giant)
    };
    let (none, giant) = cast_it(false);
    assert!(none.stack.is_empty() && !tapped(&none, giant));
    let (s, giant) = cast_it(true);
    assert_eq!(s.stack.len(), 1);
    // The Clue sacrificed in response: nothing happens.
    let clue = use_ability(&s, P0, &token_ids::CLUE, "Draw a card", vec![]).unwrap();
    let clue = resolve_top(&resolve_top(&clue));
    assert!(clue.pending.is_none() && clue.stack.is_empty() && !tapped(&clue, giant));
    let s = resolve_top(&s);
    assert!(tapped(&s, giant));
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Scry { looked, .. },
            ..
        }) => looked.len(),
        other => panic!("expected a scry, got {other:?}"),
    };
    assert_eq!(looked, 2);
    let s = keep_all(&s);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| s.turn.number > turn && s.turn.step == Step::Upkeep);
    assert!(tapped(&s, giant), "through its controller's untap step");
}

// ----- Specimen Collector -----

/// A Squirrel and a Crab; as it dies, a copy of any token you control, a
/// noncreature one too (ruling).
#[test]
fn specimen_collector_makes_two_tokens_and_copies_one() {
    let s = Scenario::new()
        .hand(P0, &[SPECIMEN_COLLECTOR, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, token(&token_ids::CLUE).unwrap())
        .permanent(P1, token(&token_ids::CLUE).unwrap())
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_stack(&play(&s, P0, &SPECIMEN_COLLECTOR, vec![]));
    let squirrel = bf(&s, P0, &token_ids::SQUIRREL);
    assert_eq!(pt(&s, squirrel), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &token_ids::CRAB)), (0, 3));
    let me = bf(&s, P0, &SPECIMEN_COLLECTOR);
    let s = play(&s, P0, &SHOCK, obj(me));
    for refused in [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &token_ids::CLUE)] {
        let at = GameAction::ChooseTargets {
            player: P0,
            targets: obj(refused),
        };
        assert!(apply(&s, at, &ApplyFlags::NONE).is_err());
    }
    let clue = bf(&s, P0, &token_ids::CLUE);
    let clues = resolve_top(&choose_targets(&s, P0, obj(clue)));
    assert_eq!(tokens(&clues, P0, &token_ids::CLUE).len(), 2);
    let squirrels = resolve_top(&choose_targets(&s, P0, obj(squirrel)));
    assert_eq!(tokens(&squirrels, P0, &token_ids::SQUIRREL).len(), 2);
}

// ----- Steelfin Whale, Thought Monitor -----

/// Affinity for artifacts; an artifact entering under your control untaps
/// the Whale.
#[test]
fn steelfin_whale_untaps_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, ORNITHOPTER])
        .hand(P0, &[STEELFIN_WHALE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = play(&s, P0, &STEELFIN_WHALE, vec![]);
    assert!(s.find_on_battlefield(P0, &STEELFIN_WHALE).is_some());
    let s = Scenario::new()
        .battlefield_tapped(P0, &[STEELFIN_WHALE])
        .hand(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let me = bf(&s, P0, &STEELFIN_WHALE);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty() && tapped(&s, me));
    let s = resolve_top(&play(&s, P0, &MIND_STONE, vec![]));
    assert!(!tapped(&s, me));
}

#[test]
fn thought_monitor_costs_less_and_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING; 7])
        .hand(P0, &[THOUGHT_MONITOR])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_stack(&play(&s, P0, &THOUGHT_MONITOR, vec![]));
    let me = bf(&s, P0, &THOUGHT_MONITOR);
    assert!(s.has_keyword(me, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Subtlety -----

/// P1 has cast `spell`, and P0 answers with Subtlety, for its mana or
/// (`evoked`) exiling a card: its triggers are on the stack.
fn subtlety_over(spell: &OracleId, evoked: Option<&OracleId>) -> GameState {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .hand(P1, std::slice::from_ref(spell))
            .hand(P0, &[SUBTLETY, OPT, SHOCK])
            .library(P1, &[FOREST, FOREST])
            .mana(P0, ManaType::Blue, 4),
        P1,
    )
    .build();
    let s = cast(&s, P1, spell, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let payment = match evoked {
        None => Payment::from_pool(),
        Some(card) => Payment {
            alternative: Some(AlternativeCost::Evoke),
            additional: vec![AdditionalCost::Exile(hand_card(&s, P0, card))],
            ..Payment::default()
        },
    };
    let s = act(
        &s,
        GameAction::cast(P0, hand_card(&s, P0, &SUBTLETY))
            .payment(payment)
            .build(),
    );
    resolve_top(&s)
}

/// The spell's owner chooses the top or the bottom; it isn't countered, so
/// "can't be countered" doesn't help it (ruling).
#[test]
fn subtlety_puts_a_creature_spell_into_its_owners_library() {
    for spell in [&HILL_GIANT, &SCRAGNOTH] {
        let s = subtlety_over(spell, None);
        assert!(s.has_keyword(bf(&s, P0, &SUBTLETY), Keyword::Flying));
        let s = choose_targets(&s, P0, obj(spell_at(&s, 0)));
        assert_eq!(s.stack.len(), 2, "no sacrifice");
        let s = resolve_top(&s);
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                player: P1,
                choice: EffectChoice::TopOrBottom { .. },
                ..
            })
        ));
        assert_eq!(library_position(&option(&s, P1, 0), P1, spell), 0);
        let bottom = option(&s, P1, 1);
        assert_eq!(library_position(&bottom, P1, spell), 2);
        assert!(bottom.stack.is_empty());
        assert!(bottom.find_on_battlefield(P0, &SUBTLETY).is_some());
    }
}

/// "Up to one": none may be chosen; a noncreature spell can't be.
#[test]
fn subtlety_may_choose_no_spell() {
    let s = choose_targets(&subtlety_over(&HILL_GIANT, None), P0, vec![]);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = subtlety_over(&DIVINATION, None);
    if s.pending.is_some() {
        let at = GameAction::ChooseTargets {
            player: P0,
            targets: obj(spell_at(&s, 0)),
        };
        assert!(apply(&s, at, &ApplyFlags::NONE).is_err());
    }
}

/// "Evoke—Exile a blue card from your hand": both abilities trigger, and
/// it's sacrificed.
#[test]
fn subtlety_evoked_is_sacrificed() {
    let s = subtlety_over(&HILL_GIANT, Some(&OPT));
    exiled(&s, &OPT);
    let s = choose_targets(&s, P0, obj(spell_at(&s, 0)));
    assert_eq!(s.stack.len(), 3, "the giant and the two triggers");
    let mut s = s;
    while s.pending.is_some() || !s.stack.is_empty() {
        s = match s.pending {
            Some(_) => option(&s, P1, 1),
            None => resolve_top(&s),
        };
    }
    assert!(s.find_in_graveyard(P0, &SUBTLETY).is_some());
    assert_eq!(library_position(&s, P1, &HILL_GIANT), 2);
}

/// A red card doesn't pay for it, nor does Subtlety itself.
#[test]
fn subtlety_evoke_needs_another_blue_card() {
    let s = Scenario::new().hand(P0, &[SUBTLETY, SHOCK]).build();
    let card = hand_card(&s, P0, &SUBTLETY);
    for exile in [card, hand_card(&s, P0, &SHOCK)] {
        let pay = Payment {
            alternative: Some(AlternativeCost::Evoke),
            additional: vec![AdditionalCost::Exile(exile)],
            ..Payment::default()
        };
        assert!(cast_from(&s, P0, card, vec![], pay).is_err());
    }
}

// ----- Suspend -----

fn suspending(target: impl Fn(Scenario) -> Scenario, card: &OracleId) -> GameState {
    let s = target(Scenario::new())
        .hand(P0, &[SUSPEND])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let at = obj(bf(&s, P1, card));
    play(&s, P0, &SUSPEND, at)
}

/// Runs to P1's next upkeep, its triggers on the stack.
fn their_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn && s.turn.active_player == P1 && !s.stack.is_empty()
    })
}

/// Exiled with two time counters and suspend: its owner casts it two
/// upkeeps later, with haste.
#[test]
fn suspend_exiles_a_creature_for_two_upkeeps() {
    let s = suspending(|s| s.battlefield(P1, &[HILL_GIANT]), &HILL_GIANT);
    let card = exiled(&s, &HILL_GIANT);
    let counters = |s: &GameState| s.object(card).unwrap().counter(&CounterKind::time());
    assert_eq!(counters(&s), 2);
    let suspended = s.objects_matching(&ObjectFilter::suspended(), P0, None);
    assert_eq!(suspended, vec![card]);
    let s = resolve_top(&their_upkeep(&s));
    assert_eq!(counters(&s), 1);
    assert!(s.stack.is_empty());
    let s = resolve_top(&their_upkeep(&s));
    assert_eq!((counters(&s), s.stack.len()), (0, 1));
    let s = resolve_top(&s);
    // Not cast, it stays exiled and is no longer suspended (ruling).
    let kept = option(&s, P1, 0);
    assert!(kept.object(card).is_some_and(|o| o.zone == Zone::Exile));
    let cast = resolve_top(&cast_from(&s, P1, card, vec![], free()).unwrap());
    let giant = bf(&cast, P1, &HILL_GIANT);
    assert!(cast.has_keyword(giant, Keyword::Haste));
}

/// "If it doesn't have suspend, it gains suspend": Errant Ephemeron keeps
/// its own, and one counter goes each upkeep.
#[test]
fn suspend_on_a_card_with_suspend() {
    let s = suspending(
        |s| s.battlefield(P1, &[ERRANT_EPHEMERON]),
        &ERRANT_EPHEMERON,
    );
    let s = their_upkeep(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let card = exiled(&s, &ERRANT_EPHEMERON);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 1);
}

/// A token exiled ceases to exist.
#[test]
fn suspend_on_a_token() {
    let s = suspending(
        |s| s.permanent(P1, token(&token_ids::SQUIRREL).unwrap()),
        &token_ids::SQUIRREL,
    );
    assert!(s.exile.is_empty() && s.stack.is_empty());
}

/// Rule 702.62a: "you may play it": a land that was a creature is played as
/// the last counter goes, if its owner still has a land to play this turn.
#[test]
fn suspend_on_a_land_creature_plays_the_land() {
    let s = suspending(|s| s.battlefield(P1, &[DRYAD_ARBOR]), &DRYAD_ARBOR);
    let s = resolve_top(&their_upkeep(&s));
    let s = resolve_top(&resolve_top(&their_upkeep(&s)));
    let arbor = exiled(&s, &DRYAD_ARBOR);
    let played = act(&s, GameAction::play_land(P1, arbor).build());
    assert!(played.find_on_battlefield(P1, &DRYAD_ARBOR).is_some());
    let declined = option(&s, P1, 0);
    exiled(&declined, &DRYAD_ARBOR);
}

// ----- Svyelun of Sea and Sky -----

/// Indestructible with two other Merfolk; her damage kills her when one
/// leaves (ruling).
#[test]
fn svyelun_is_indestructible_with_two_other_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[SVYELUN_OF_SEA_AND_SKY, RAVING_VISIONARY])
        .battlefield(P0, &[MERFOLK_OF_THE_PEARL_TRIDENT])
        .battlefield(P1, &[MERFOLK_OF_THE_PEARL_TRIDENT])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK, SHOCK])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 3)
        .build();
    let me = bf(&s, P0, &SVYELUN_OF_SEA_AND_SKY);
    let merfolk = bf(&s, P0, &MERFOLK_OF_THE_PEARL_TRIDENT);
    assert!(s.has_keyword(me, Keyword::Indestructible));
    let s = play(&play(&s, P0, &LIGHTNING_BOLT, obj(me)), P0, &SHOCK, obj(me));
    assert!(s.find_on_battlefield(P0, &SVYELUN_OF_SEA_AND_SKY).is_some());
    let s = play(&s, P0, &SHOCK, obj(merfolk));
    assert!(s.find_in_graveyard(P0, &SVYELUN_OF_SEA_AND_SKY).is_some());
}

/// She draws as she attacks; the other Merfolk have ward {1}, she hasn't.
#[test]
fn svyelun_draws_and_wards_the_others() {
    let board = |shock_mana| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SVYELUN_OF_SEA_AND_SKY, RAVING_VISIONARY])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, shock_mana)
            .build()
    };
    let s = board(2);
    let (me, other) = (
        bf(&s, P0, &SVYELUN_OF_SEA_AND_SKY),
        bf(&s, P0, &RAVING_VISIONARY),
    );
    let at = |s: &GameState, t| cast(s, P1, &SHOCK, obj(t), Payment::from_pool());
    assert_eq!(at(&s, me).stack.len(), 1);
    let warded = at(&s, other);
    assert_eq!(warded.stack.len(), 2);
    let paid = pay(&resolve_top(&warded), P1, Some(Payment::from_pool()));
    let paid = resolve_stack(&paid);
    assert!(paid.find_in_graveyard(P0, &RAVING_VISIONARY).is_some());
    let unpaid = pay(&resolve_top(&warded), P1, None);
    assert!(
        resolve_stack(&unpaid)
            .find_on_battlefield(P0, &RAVING_VISIONARY)
            .is_some()
    );

    let s = Scenario::new()
        .battlefield(P0, &[SVYELUN_OF_SEA_AND_SKY])
        .library(P0, &[ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let me = bf(&s, P0, &SVYELUN_OF_SEA_AND_SKY);
    assert!(!s.has_keyword(me, Keyword::Indestructible));
    let s = resolve_top(&attack(&s, P0, &[me], P1));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Sweep the Skies -----

/// Converge: a Thopter for each color spent, X letting you spend more
/// (rulings); none when it's cast free, and colorless isn't a color.
#[test]
fn sweep_the_skies_counts_colors() {
    let thopters = |x: u32, mana: &[(ManaType, u32)]| {
        let s = mana
            .iter()
            .fold(Scenario::new().hand(P0, &[SWEEP_THE_SKIES]), |s, (m, n)| {
                s.mana(P0, *m, *n)
            });
        let s = cast_x(
            &s.build(),
            P0,
            &SWEEP_THE_SKIES,
            vec![],
            x,
            Payment::from_pool(),
        );
        tokens(&resolve_top(&s), P0, &token_ids::THOPTER_1_1_COLORLESS).len()
    };
    use ManaType::*;
    assert_eq!(thopters(0, &[(Blue, 2)]), 1);
    let all = [(White, 1), (Blue, 2), (Black, 1), (Red, 1), (Green, 1)];
    assert_eq!(thopters(4, &all), 5);
    assert_eq!(thopters(2, &[(Blue, 2), (Colorless, 2)]), 1);
}

// ----- Tide Shaper -----

fn tide_shaper(kick: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[TIDE_SHAPER, SHOCK])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let payment = Payment {
        additional: match kick {
            true => vec![AdditionalCost::Kicker { times: 1 }],
            false => vec![],
        },
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &TIDE_SHAPER, vec![], payment));
    (s, forest)
}

/// Kicked, the land is an Island only for as long as Tide Shaper stays
/// (ruling: it has {T}: Add {U} and loses its other land type).
#[test]
fn tide_shaper_floods_a_land_while_it_stays() {
    let (s, forest) = tide_shaper(true);
    let me = bf(&s, P0, &TIDE_SHAPER);
    assert_eq!(pt(&s, me), (1, 1), "your own Island doesn't count");
    let trigger = choose_targets(&s, P0, obj(forest));
    let s = resolve_top(&trigger);
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Island") && !c.has_subtype("Forest"));
    assert_eq!(pt(&s, me), (2, 2));
    let s = act(&s, GameAction::pass(P0));
    let blue = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(blue.player(P1).mana_pool.get(ManaType::Blue), 1);
    // Two damage kills the 2/2: the land is a Forest again.
    let s = play(&resolve_top(&trigger), P0, &SHOCK, obj(me));
    assert!(s.find_in_graveyard(P0, &TIDE_SHAPER).is_some());
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Forest") && !c.has_subtype("Island"));
    // Gone before the ability resolves: nothing happens (ruling).
    let s = play(&trigger, P0, &SHOCK, obj(me));
    let s = resolve_stack(&s);
    assert!(s.characteristics(forest).unwrap().has_subtype("Forest"));
}

/// Not kicked, nothing triggers.
#[test]
fn tide_shaper_unkicked() {
    let (s, _) = tide_shaper(false);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Vedalken Infiltrator -----

#[test]
fn vedalken_infiltrator_with_metalcraft() {
    let with = |artifacts: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[VEDALKEN_INFILTRATOR])
            .battlefield(P0, &vec![SOL_RING; artifacts])
            .battlefield(P1, &[SOL_RING, SOL_RING])
            .build();
        let me = bf(&s, P0, &VEDALKEN_INFILTRATOR);
        assert!(s.cant_be_blocked(me));
        pt(&s, me)
    };
    assert_eq!((with(2), with(3)), ((1, 3), (2, 3)));
}

/// Rule 305.7: a land creature that becomes an Island keeps its creature type
/// and color, and loses its other abilities and land types (ruling).
#[test]
fn tide_shaper_leaves_a_land_creature_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[DRYAD_ARBOR])
        .hand(P0, &[TIDE_SHAPER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let arbor = bf(&s, P1, &DRYAD_ARBOR);
    let kicked = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &TIDE_SHAPER, vec![], kicked));
    let s = resolve_top(&choose_targets(&s, P0, obj(arbor)));
    let c = s.characteristics(arbor).unwrap();
    assert!(c.has_type(CardType::Creature) && c.has_type(CardType::Land));
    assert!(c.has_subtype("Island") && c.has_subtype("Dryad") && !c.has_subtype("Forest"));
    assert_eq!(c.colors, vec![Color::Green]);
}

/// It's exiled for its owner, whoever controlled it and cast Suspend.
#[test]
fn suspend_counts_down_in_its_owners_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[ACT_OF_TREASON, SUSPEND])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[FOREST; 8])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &ACT_OF_TREASON, obj(giant));
    let s = play(&s, P0, &SUSPEND, obj(giant));
    let s = resolve_top(&their_upkeep(&s));
    let s = resolve_stack(&their_upkeep(&s));
    let card = exiled(&s, &HILL_GIANT);
    let s = resolve_top(&cast_from(&s, P1, card, vec![], free()).unwrap());
    assert!(s.has_keyword(bf(&s, P1, &HILL_GIANT), Keyword::Haste));
}

/// 205.1b: a Vehicle that becomes a 0/0 artifact creature keeps its subtype
/// and abilities, its printed power and toughness replaced.
#[test]
fn rise_and_shine_on_a_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[SMUGGLERS_COPTER])
        .hand(P0, &[RISE_AND_SHINE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let copter = bf(&s, P0, &SMUGGLERS_COPTER);
    let s = play(&s, P0, &RISE_AND_SHINE, obj(copter));
    assert_eq!(pt(&s, copter), (4, 4));
    assert!(s.characteristics(copter).unwrap().has_subtype("Vehicle"));
    assert!(s.has_keyword(copter, Keyword::Flying));
}

// ----- Interactions of Murktide Regent, Dress Down and Specimen Collector -----

/// Each instant and sorcery card, wherever it goes: shuffled into the library
/// or cast with flashback.
#[test]
fn murktide_regent_grows_as_cards_are_shuffled_away_or_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[MURKTIDE_REGENT])
        .hand(P0, &[BLESSED_RESPITE])
        .graveyard(P0, &[OPT, STRIKE_IT_RICH, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let me = bf(&s, P0, &MURKTIDE_REGENT);
    let shuffled = play(&s, P0, &BLESSED_RESPITE, vec![Target::Player(P0)]);
    assert_eq!(shuffled.stack.len(), 2);
    assert_eq!(plus_counters(&resolve_stack(&shuffled), me), 2);

    let card = s.find_in_graveyard(P0, &STRIKE_IT_RICH).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let cast = cast_from(&s, P0, card, vec![], flashback).unwrap();
    assert_eq!(cast.stack.len(), 2);
    let done = resolve_stack(&cast);
    assert_eq!(plus_counters(&done, me), 1, "it's exiled from the stack");
}

/// Rules 613.1f and 614.12: a Construct token loses its bonus and dies, and a
/// creature with modular enters with no counter.
#[test]
fn dress_down_kills_constructs_and_arcbound_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .permanent(P0, token(&token_ids::CONSTRUCT_0_0_COLORLESS).unwrap())
        .hand(P0, &[DRESS_DOWN, ARCBOUND_MOUSER])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let construct = bf(&s, P0, &token_ids::CONSTRUCT_0_0_COLORLESS);
    assert_eq!(pt(&s, construct), (2, 2));
    let pay = Payment::from_pool;
    let s = resolve_stack(&cast(&s, P0, &DRESS_DOWN, vec![], pay()));
    assert!(s.object(construct).is_none());
    let s = resolve_stack(&cast(&s, P0, &ARCBOUND_MOUSER, vec![], pay()));
    assert!(s.find_in_graveyard(P0, &ARCBOUND_MOUSER).is_some());
}

/// A copy of a Clue is a Clue token being created: with Academy Manufactor,
/// one of each instead.
#[test]
fn specimen_collector_copies_a_clue_with_academy_manufactor() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECIMEN_COLLECTOR, ACADEMY_MANUFACTOR])
        .permanent(P0, token(&token_ids::CLUE).unwrap())
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &SHOCK, obj(bf(&s, P0, &SPECIMEN_COLLECTOR)));
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, obj(bf(&s, P0, &token_ids::CLUE))),
        None => s,
    };
    let s = resolve_stack(&s);
    let made = |name: &str| s.permanents().filter(|o| o.card.name == name).count();
    assert_eq!(
        [
            made("Clue Token"),
            made("Food Token"),
            made("Treasure Token")
        ],
        [2, 1, 1]
    );
}
