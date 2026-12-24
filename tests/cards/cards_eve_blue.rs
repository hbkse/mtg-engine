//! Eventide (EVE) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::effect::TextWord;
use mtg_engine::*;

/// Casts `card` from P0's graveyard with retrace, discarding the first
/// Forest in P0's hand, paying from the pool.
fn retrace(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let spell = s.find_in_graveyard(P0, card).unwrap();
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    cast_from(
        s,
        P0,
        spell,
        targets,
        Payment {
            additional: vec![AdditionalCost::Discard(land)],
            ..Payment::from_pool()
        },
    )
}

/// Glamerdye: "Change the text of target spell or permanent by replacing
/// all instances of one color word with another. Retrace". Rulings: the
/// words are chosen as it resolves; only color words.
#[test]
fn glamerdye_retraced_offers_color_words() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[GLAMERDYE])
        .hand(P0, &[FOREST])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&retrace(&s, &GLAMERDYE, vec![Target::Object(cub)]).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChangeText { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a text change choice, got {:?}", s.pending);
    };
    assert!(options.iter().all(|(from, to)| {
        matches!(from, TextWord::Color(_)) && matches!(to, TextWord::Color(_)) && from != to
    }));
}

/// Oona's Grace: "Target player draws a card. Retrace". Ruling: a retrace
/// instant keeps its instant timing (here, in the upkeep).
#[test]
fn oonas_grace_retraced_at_instant_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .mana(P0, ManaType::Blue, 3)
        .graveyard(P0, &[OONAS_GRACE])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let mut s = retrace(&s, &OONAS_GRACE, vec![Target::Player(P0)]).unwrap();
    s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &OONAS_GRACE).is_some());
}

/// Retrace needs a land card: with only nonland cards in hand it can't be
/// cast from the graveyard.
#[test]
fn oonas_grace_cant_be_retraced_without_a_land_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .graveyard(P0, &[OONAS_GRACE])
        .hand(P0, &[BEAR_CUB])
        .build();
    let spell = s.find_in_graveyard(P0, &OONAS_GRACE).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            spell,
            vec![Target::Player(P0)],
            Payment {
                additional: vec![AdditionalCost::Discard(bear)],
                ..Payment::from_pool()
            },
        )
        .is_err()
    );
}

/// Sanity Grinding: "Chroma — Reveal the top ten cards of your library.
/// For each blue mana symbol in the mana costs of the revealed cards,
/// target opponent mills a card. Then put the cards you revealed this way
/// on the bottom of your library in any order." Ruling: with fewer than
/// ten cards, all are revealed; hybrid symbols count.
#[test]
fn sanity_grinding_mills_for_each_blue_symbol_revealed() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[SANITY_GRINDING])
        // {U}{U}{U}, {5}{U/R}{U/R} and a land: five blue symbols.
        .library(P0, &[SANITY_GRINDING, CALL_THE_SKYBREAKER, ISLAND])
        .library(P1, &[FOREST; 8])
        .build();
    let s = cast(
        &s,
        P0,
        &SANITY_GRINDING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The revealed cards go to the bottom in an order P0 chooses.
    let s = match &s.pending {
        Some(Decision::EffectChoice { player, .. }) => {
            let library = s.player(P0).library.clone();
            choose(&s, *player, library)
        }
        _ => s,
    };
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).graveyard.len(), 5);
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P0).library.len(), 3);
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn perm(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_to_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

/// Banishing Knack: the creature gains "{T}: Return target nonland permanent
/// to its owner's hand" until end of turn; its controller uses it, and
/// summoning sickness applies.
#[test]
fn banishing_knack_grants_a_bounce_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[BANISHING_KNACK])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = perm(&s, P0, &GRIZZLY_BEARS);
    let giant = perm(&s, P1, &HILL_GIANT);
    let forest = perm(&s, P1, &FOREST);
    let s = resolve_all(&cast(
        &s,
        P0,
        &BANISHING_KNACK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, bear, "Return target nonland permanent");
    assert!(
        activate(
            &s,
            P0,
            bear,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let s = resolve_all(
        &activate(
            &s,
            P0,
            bear,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Banishing Knack: summoning sickness applies to the granted {T} ability.
#[test]
fn banishing_knack_needs_an_unsick_creature() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, BANISHING_KNACK])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bear = perm(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_all(&cast(
        &s,
        P0,
        &BANISHING_KNACK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let giant = perm(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, bear, "Return target nonland permanent");
    assert!(
        activate(
            &s,
            P0,
            bear,
            i,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err()
    );
}

/// Cache Raiders: at your upkeep, return a permanent you control to your
/// hand (chosen as it resolves; it may be Cache Raiders itself).
#[test]
fn cache_raiders_returns_a_permanent_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CACHE_RAIDERS, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.pending.is_some());
    let s = pass_to_decision(&s);
    let bear = perm(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_all(&choose(&s, P0, vec![bear]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &CACHE_RAIDERS).is_some());
}

/// Dream Fracture: counter target spell; its controller draws a card; you
/// draw a card.
#[test]
fn dream_fracture_counters_and_both_draw() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[DREAM_FRACTURE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_all(&cast(
        &s,
        P0,
        &DREAM_FRACTURE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P1).hand.len(), 1, "its controller drew");
    assert_eq!(s.player(P0).hand.len(), 1, "and so did you");
}

/// Dream Thief: draws only if you've cast another blue spell this turn
/// (itself doesn't count; one cast in response does).
#[test]
fn dream_thief_needs_another_blue_spell() {
    // Alone: no card.
    let s = Scenario::new()
        .hand(P0, &[DREAM_THIEF])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_all(&cast(&s, P0, &DREAM_THIEF, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 0);
    // After another blue spell: draws.
    let s = Scenario::new()
        .hand(P0, &[DREAM_THIEF, OPT])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let mut s = resolve_all(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    if s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    let s = resolve_all(&s);
    let before = s.player(P0).hand.len();
    let s = resolve_all(&cast(&s, P0, &DREAM_THIEF, vec![], Payment::from_pool()));
    assert_eq!(
        s.player(P0).hand.len(),
        before - 1 + 1,
        "Thief left, drew one"
    );
}

/// Dream Thief ruling: the check is made on resolution, so a blue spell cast
/// in response to the trigger counts.
#[test]
fn dream_thief_counts_a_blue_spell_cast_in_response() {
    let s = Scenario::new()
        .hand(P0, &[DREAM_THIEF, OPT])
        .unknown_library(P0, 8)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &DREAM_THIEF, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let mut s = s;
    for _ in 0..6 {
        if s.pending.is_some() {
            s = choose(&s, P0, vec![]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    // Opt drew one and the Thief's trigger drew one.
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Glen Elendra Archmage: {U}, sacrifice: counter target noncreature spell;
/// persist returns it once.
#[test]
fn glen_elendra_archmage_counters_a_noncreature_spell_and_persists() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GLEN_ELENDRA_ARCHMAGE])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let a = perm(&s, P0, &GLEN_ELENDRA_ARCHMAGE);
    // A creature spell isn't a legal target.
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = s.stack[0].source_object();
    let i = ability_index(&s, a, "Counter target noncreature spell");
    assert!(
        activate(
            &s,
            P0,
            a,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GLEN_ELENDRA_ARCHMAGE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let a = perm(&s, P0, &GLEN_ELENDRA_ARCHMAGE);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_all(
        &activate(
            &s,
            P0,
            a,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 20, "countered");
    let back = perm(&s, P0, &GLEN_ELENDRA_ARCHMAGE);
    assert_eq!((s.power(back), s.toughness(back)), (Some(1), Some(1)));
}

/// Idle Thoughts: {2}: draw a card only if you have no cards in hand when it
/// resolves.
#[test]
fn idle_thoughts_draws_only_with_an_empty_hand() {
    for (hand, drawn) in [(0usize, 1usize), (2, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[IDLE_THOUGHTS])
            .unknown_hand(P0, hand)
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let it = perm(&s, P0, &IDLE_THOUGHTS);
        let s = resolve_all(&activate(&s, P0, it, 0, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).hand.len(), hand + drawn);
    }
}

/// Indigo Faerie: a permanent becomes blue in addition to its other colors; a
/// colorless one is simply blue.
#[test]
fn indigo_faerie_adds_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[INDIGO_FAERIE, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let f = perm(&s, P0, &INDIGO_FAERIE);
    let bear = perm(&s, P0, &GRIZZLY_BEARS);
    let forest = perm(&s, P0, &FOREST);
    let i = ability_index(&s, f, "becomes blue");
    let s = resolve_all(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let colors = s.characteristics(bear).unwrap().colors.clone();
    assert!(colors.contains(&Color::Green) && colors.contains(&Color::Blue));
    let s = resolve_all(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.characteristics(forest).unwrap().colors, vec![Color::Blue]);
}

/// Inundate: return all nonblue creatures to their owners' hands; blue
/// creatures stay.
#[test]
fn inundate_bounces_only_nonblue_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, INDIGO_FAERIE])
        .battlefield(P1, &[HILL_GIANT, PATROL_SIGNALER])
        .hand(P0, &[INUNDATE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_all(&cast(&s, P0, &INUNDATE, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &PATROL_SIGNALER).is_some());
    assert!(s.find_on_battlefield(P0, &INDIGO_FAERIE).is_some());
}

/// Merrow Levitator: {T}: target creature gains flying until end of turn;
/// whenever you cast a blue spell, you may untap it.
#[test]
fn merrow_levitator_grants_flying_and_untaps_for_blue_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MERROW_LEVITATOR, GRIZZLY_BEARS])
        .hand(P0, &[OPT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let m = perm(&s, P0, &MERROW_LEVITATOR);
    let bear = perm(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, m, "gains flying");
    let s = resolve_all(
        &activate(&s, P0, m, i, vec![Target::Object(bear)], Payment::default()).unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying) && tapped(&s, m));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = pass_to_decision(&s);
    let s = option(&s, P0, 1);
    assert!(!tapped(&s, m));
}

/// Razorfin Abolisher: {1}{U}, {T}: return target creature with a counter on
/// it (any kind) to its owner's hand.
#[test]
fn razorfin_abolisher_bounces_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZORFIN_ABOLISHER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let r = perm(&s, P0, &RAZORFIN_ABOLISHER);
    let bear = perm(&s, P1, &GRIZZLY_BEARS);
    let giant = perm(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, r, "Return target creature");
    assert!(
        activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "no counter"
    );
    let s = resolve_all(
        &activate(
            &s,
            P0,
            r,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Talonrend: flying; {U/R}: +1/-1 until end of turn (blue or red mana).
#[test]
fn talonrend_pumps_with_blue_or_red() {
    let s = Scenario::new()
        .battlefield(P0, &[TALONREND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = perm(&s, P0, &TALONREND);
    assert_eq!((s.power(t), s.toughness(t)), (Some(0), Some(5)));
    let i = ability_index(&s, t, "+1/-1");
    let s = resolve_all(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_all(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(t), s.toughness(t)), (Some(2), Some(3)));
}

/// Wake Thrasher: whenever a permanent you control becomes untapped, +1/+1
/// until end of turn: once per permanent untapped in the untap step.
#[test]
fn wake_thrasher_triggers_once_per_permanent_untapped() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[WAKE_THRASHER])
        .battlefield_tapped(P0, &[FOREST, FOREST, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let w = perm(&s, P0, &WAKE_THRASHER);
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert_eq!(s.power(w), Some(4), "three permanents untapped");
}

/// Wake Thrasher: an untap during the turn counts too (Merrow Levitator
/// untapping itself is a permanent you control becoming untapped).
#[test]
fn wake_thrasher_counts_a_levitator_untapping() {
    let s = Scenario::new()
        .battlefield(P0, &[WAKE_THRASHER, MERROW_LEVITATOR])
        .hand(P0, &[OPT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let m = perm(&s, P0, &MERROW_LEVITATOR);
    let w = perm(&s, P0, &WAKE_THRASHER);
    let i = ability_index(&s, m, "gains flying");
    let s =
        resolve_all(&activate(&s, P0, m, i, vec![Target::Object(w)], Payment::default()).unwrap());
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = pass_to_decision(&s);
    let s = option(&s, P0, 1);
    let s = resolve_all(&s);
    assert_eq!(s.power(w), Some(2));
}

/// Wilderness Hypnotist: {T}: target red or green creature gets -2/-0.
#[test]
fn wilderness_hypnotist_shrinks_red_or_green_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[WILDERNESS_HYPNOTIST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, INDIGO_FAERIE])
        .build();
    let h = perm(&s, P0, &WILDERNESS_HYPNOTIST);
    let bear = perm(&s, P1, &GRIZZLY_BEARS);
    let faerie = perm(&s, P1, &INDIGO_FAERIE);
    let i = ability_index(&s, h, "red or green creature");
    assert!(
        activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(faerie)],
            Payment::default()
        )
        .is_err(),
        "blue isn't red or green"
    );
    let s = resolve_all(
        &activate(&s, P0, h, i, vec![Target::Object(bear)], Payment::default()).unwrap(),
    );
    assert_eq!(s.power(bear), Some(0));
}
