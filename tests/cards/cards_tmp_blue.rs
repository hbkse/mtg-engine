//! Tempest (TMP): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// `player` takes their one special action, paying `additional`.
fn ignore(s: &GameState, player: PlayerId, additional: Vec<AdditionalCost>) -> GameState {
    let offers = queries::special_actions(s, player);
    assert_eq!(offers.len(), 1);
    act(
        s,
        GameAction::TakeSpecialAction {
            player,
            index: offers[0].index,
            payment: Payment {
                additional,
                ..Payment::default()
            },
        },
    )
}

/// The creature's controller may sacrifice a permanent to use it this turn.
#[test]
fn volraths_curse_can_be_ignored_for_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[IMAGECRAFTER, FOREST])
        .attached(P1, &VOLRATHS_CURSE, P0, &IMAGECRAFTER)
        .build();
    let id = s.find_on_battlefield(P0, &IMAGECRAFTER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let tap = |s: &GameState| activate(s, P0, id, 0, vec![Target::Object(id)], Payment::default());
    assert!(tap(&s).is_err() && s.cant_attack(id) && s.cant_block(id));
    assert!(queries::special_actions(&s, P1).is_empty());
    let s = ignore(&s, P0, vec![AdditionalCost::Sacrifice(forest)]);
    assert!(tap(&s).is_ok() && !s.cant_attack(id) && !s.cant_block(id));
    assert!(queries::special_actions(&s, P0).is_empty());
}

/// Whether `P0` can cast `spell` for `payment` on the opponent's turn.
fn on_their_turn(s: &GameState) -> GameState {
    act(s, GameAction::pass(P1))
}

/// Rootwater Shaman: Aura spells with enchant creature at instant speed,
/// not one with another enchant ability.
#[test]
fn rootwater_shaman_gives_auras_that_enchant_creatures_flash() {
    let s = plenty(Scenario::new().active_player(P1), P0)
        .battlefield(P0, &[ROOTWATER_SHAMAN, FOREST])
        .hand(P0, &[HOLY_STRENGTH, WILD_GROWTH])
        .build();
    let s = on_their_turn(&s);
    let shaman = s.find_on_battlefield(P0, &ROOTWATER_SHAMAN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let try_on = |card: &OracleId, on| {
        try_cast(&s, P0, card, vec![Target::Object(on)], Payment::from_pool())
    };
    assert!(try_on(&WILD_GROWTH, forest).is_err());
    let s = resolve_top(&try_on(&HOLY_STRENGTH, shaman).unwrap());
    assert_eq!(s.power(shaman), Some(3));
}

/// Escaped Shapeshifter: each of the listed abilities an opponent's creature
/// has, protection from each color it's from; not one of yours, and not
/// another Escaped Shapeshifter's.
#[test]
fn escaped_shapeshifter_has_what_an_opponents_creature_has() {
    let s = Scenario::new()
        .battlefield(P0, &[ESCAPED_SHAPESHIFTER, SERRA_ANGEL])
        .build();
    let it = s.find_on_battlefield(P0, &ESCAPED_SHAPESHIFTER).unwrap();
    assert!(!s.has_keyword(it, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, WHITE_KNIGHT, ESCAPED_SHAPESHIFTER])
        .add_to(&s);
    assert!(s.has_keyword(it, Keyword::Flying));
    assert!(s.has_keyword(it, Keyword::FirstStrike));
    assert!(!s.has_keyword(it, Keyword::Trample));
    assert!(!s.has_keyword(it, Keyword::Vigilance));
    let protections = s
        .characteristics(it)
        .unwrap()
        .abilities
        .iter()
        .filter(|a| matches!(a, Ability::ProtectionFrom(_)))
        .count();
    assert_eq!(protections, 1, "from black, as White Knight");
}

/// Interdict: an activated ability whose source was sacrificed for it can be
/// countered, and a creature's ability but not a triggered one; the
/// permanent's abilities can't be activated again this turn; you draw.
#[test]
fn interdict_counters_an_activated_ability_and_locks_its_source() {
    let s = plenty(Scenario::new().active_player(P1), P0)
        .battlefield(P1, &[PRODIGAL_SORCERER, MOGG_FANATIC, GOBLIN_BOMBARDMENT])
        .hand(P0, &[INTERDICT])
        .unknown_library(P0, 3)
        .build();
    let respond = |source: &OracleId, payment| {
        let id = s.find_on_battlefield(P1, source).unwrap();
        let on = vec![Target::Player(P0)];
        let s = act(
            &activate(&s, P1, id, 0, on, payment).unwrap(),
            GameAction::pass(P1),
        );
        let ability = Target::Object(s.stack[0].ability_id.unwrap());
        let s = cast(&s, P0, &INTERDICT, vec![ability], Payment::from_pool());
        let s = resolve_top(&s);
        assert!(s.stack.is_empty());
        assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (20, 1));
        s
    };
    respond(&PRODIGAL_SORCERER, Payment::default());
    let fanatic = s.find_on_battlefield(P1, &MOGG_FANATIC).unwrap();
    respond(&MOGG_FANATIC, Payment::default());
    let sacrifice = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    let s = respond(&GOBLIN_BOMBARDMENT, sacrifice(fanatic));
    let bombardment = s.find_on_battlefield(P1, &GOBLIN_BOMBARDMENT).unwrap();
    let tim = s.find_on_battlefield(P1, &PRODIGAL_SORCERER).unwrap();
    let on = || vec![Target::Player(P0)];
    assert!(activate(&s, P1, bombardment, 0, on(), sacrifice(tim)).is_err());
    assert!(activate(&s, P1, tim, 0, on(), Payment::default()).is_ok());
}

/// Intuition: you find three, the opponent picks the one you keep.
#[test]
fn intuition_lets_the_opponent_choose_your_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[INTUITION])
        .library(P0, &[SHOCK, FOREST, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let find = |s: &GameState, c: &OracleId| find_in_library(s, P0, c).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTUITION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let three = [&SHOCK, &GRIZZLY_BEARS, &HILL_GIANT].map(|c| find(&s, c));
    let s = choose(&s, P0, three.to_vec());
    let forest = find(&s, &FOREST);
    let pick = |id| GameAction::ChooseObjects {
        player: P1,
        objects: vec![id],
    };
    assert!(apply(&s, pick(forest), &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![find(&s, &SHOCK)]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    for c in [&GRIZZLY_BEARS, &HILL_GIANT] {
        assert!(s.find_in_graveyard(P0, c).is_some());
    }
    assert_eq!(s.player(P0).library, vec![find(&s, &FOREST)]);
}

/// Legacy's Allure: the target's power is compared with the counters it had
/// as it was sacrificed, again as the ability resolves; control lasts.
#[test]
fn legacys_allure_takes_a_creature_no_stronger_than_its_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LEGACYS_ALLURE])
        .counters(
            P0,
            &LEGACYS_ALLURE,
            CounterKind::Named("treasure".into()),
            2,
        )
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GIANT_GROWTH])
        .build();
    let allure = s.find_on_battlefield(P0, &LEGACYS_ALLURE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, allure, "Gain control");
    let take = |id| {
        let on = vec![Target::Object(id)];
        activate(&s, P0, allure, i, on, Payment::default())
    };
    assert!(take(giant).is_err());
    let s = take(bears).unwrap();
    assert_eq!(
        resolve_top(&s).object(bears).unwrap().controller,
        P0,
        "compared with the two counters it had"
    );
    let on = vec![Target::Object(bears)];
    let grown = resolve_stack(&cast(&s, P0, &GIANT_GROWTH, on, Payment::from_pool()));
    assert_eq!(grown.object(bears).unwrap().controller, P1);
}

/// Legerdemain: the second target shares an artifact or creature type with
/// the first; two of the same player's change nothing.
#[test]
fn legerdemain_exchanges_two_permanents_sharing_a_type() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT, MIND_STONE, ORNITHOPTER, MOUNTAIN])
        .hand(P0, &[LEGERDEMAIN])
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let bears = find(P0, &GRIZZLY_BEARS);
    let swap = |a, b| {
        let on = vec![Target::Object(a), Target::Object(b)];
        try_cast(&s, P0, &LEGERDEMAIN, on, Payment::from_pool())
    };
    let (giant, stone, thopter) = (
        find(P1, &HILL_GIANT),
        find(P1, &MIND_STONE),
        find(P1, &ORNITHOPTER),
    );
    assert!(swap(bears, stone).is_err());
    assert!(swap(bears, bears).is_err());
    assert!(swap(find(P0, &FOREST), find(P1, &MOUNTAIN)).is_err());
    assert!(swap(stone, thopter).is_ok(), "both artifacts");
    let done = resolve_top(&swap(bears, giant).unwrap());
    assert_eq!(done.object(bears).unwrap().controller, P1);
    assert_eq!(done.object(giant).unwrap().controller, P0);
}

/// Skyshroud Condor: only after you've cast another spell this turn.
#[test]
fn skyshroud_condor_needs_another_spell_first() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SKYSHROUD_CONDOR, SHOCK])
        .build();
    assert!(try_cast(&s, P0, &SKYSHROUD_CONDOR, vec![], Payment::from_pool()).is_err());
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&shock);
    assert!(try_cast(&s, P0, &SKYSHROUD_CONDOR, vec![], Payment::from_pool()).is_ok());
}

/// Precognition: your upkeep, their top card, to the bottom if you like.
#[test]
fn precognition_moves_their_top_card_to_the_bottom() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[PRECOGNITION])
        .library(P1, &[SHOCK, FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = to_upkeep_trigger(&s);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let looked = option(&resolve_top(&s), P0, 1);
    let top = |s: &GameState| s.object(s.player(P1).library[0]).unwrap().card.name.clone();
    assert_eq!(top(&option(&looked, P0, 1)), "Forest");
    assert_eq!(top(&option(&looked, P0, 0)), "Shock");
}

/// Unstable Shapeshifter becomes a copy of each creature that enters, with
/// this ability still; the creature's enters ability doesn't trigger for it.
#[test]
fn unstable_shapeshifter_copies_each_creature_that_enters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[UNSTABLE_SHAPESHIFTER])
        .hand(P0, &[WALL_OF_BLOSSOMS, HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let it = s.find_on_battlefield(P0, &UNSTABLE_SHAPESHIFTER).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &WALL_OF_BLOSSOMS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(it).unwrap().name, "Wall of Blossoms");
    assert_eq!(s.player(P0).hand.len(), 2, "only the real Wall drew");
    let s = resolve_stack(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.characteristics(it).unwrap().name, "Hill Giant");
    assert_eq!((s.power(it), s.toughness(it)), (Some(3), Some(3)));
}

/// Duplicity: the five cards face down, swapped for your hand in your
/// upkeep, and into their owner's graveyard when you lose control of it, by
/// an opponent taking it or by it leaving.
#[test]
fn duplicity_swaps_your_hand_until_you_lose_control_of_it() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DUPLICITY, SHOCK])
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS, MOUNTAIN, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&cast(&s, P0, &DUPLICITY, vec![], Payment::from_pool()));
    let duplicity = s.find_on_battlefield(P0, &DUPLICITY).unwrap();
    assert_eq!(s.exile.len(), 5);
    assert!(s.exile.iter().all(|id| s.object(*id).unwrap().face_down));
    // The discard at the end step is the Shock (the only card in hand).
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = Scenario::new().hand(P0, &[GRIZZLY_BEARS]).add_to(&s);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 5);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert_eq!(s.exile.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = plenty(Scenario::new().hand(P0, &[HARMLESS_OFFERING]), P0).add_to(&s);
    let taken = resolve_stack(&give_away(&s, P0, duplicity));
    assert_eq!(taken.object(duplicity).unwrap().controller, P1);
    assert!(taken.exile.is_empty());
    assert!(taken.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// The spell on top of the stack exiled by `P0`'s Ertai's Meddling for X.
fn meddled(s: &GameState, x: u32) -> GameState {
    let spell = Target::Object(s.stack.last().unwrap().source_object());
    resolve_top(&cast_x(
        s,
        P0,
        &ERTAIS_MEDDLING,
        vec![spell],
        x,
        Payment::from_pool(),
    ))
}

/// Ertai's Meddling: the spell waits in exile with X delay counters, loses
/// one in each of its controller's upkeeps, and goes back onto the stack
/// with its target and buyback when the last is gone. X can't be 0.
#[test]
fn ertais_meddling_delays_a_spell() {
    let s = plenty(plenty(Scenario::new().active_player(P1).turn(2), P0), P1)
        .hand(P1, &[SHOCK])
        .hand(P0, &[ERTAIS_MEDDLING])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let shock = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = on_their_turn(&shock);
    let card = s.find_in_hand(P0, &ERTAIS_MEDDLING).unwrap();
    let spell = Target::Object(s.stack[0].source_object());
    let zero = GameAction::cast(P0, card)
        .targets(vec![spell])
        .payment(Payment::from_pool())
        .x(0)
        .build();
    assert!(apply(&s, zero, &ApplyFlags::NONE).is_err());
    let s = meddled(&s, 2);
    assert!(s.stack.is_empty());
    let delay = |s: &GameState| {
        let id = s.exile[0];
        s.object(id).unwrap().counters[&CounterKind::Named("delay".into())]
    };
    assert_eq!(delay(&s), 2);
    let s = resolve_top(&to_upkeep_trigger(&s));
    assert_eq!((s.turn.active_player, delay(&s)), (P1, 1));
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    let s = resolve_top(&to_upkeep_trigger(&s));
    assert!(s.exile.is_empty());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// Thalakos Dreamsower: the creature it taps stays tapped through its
/// controller's untap step while the Dreamsower does.
#[test]
fn thalakos_dreamsower_holds_a_creature_while_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .turn(2)
        .battlefield(P0, &[THALAKOS_DREAMSOWER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let sower = s.find_on_battlefield(P0, &THALAKOS_DREAMSOWER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[sower], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_stack(&s);
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(giant).unwrap().tapped);
}
