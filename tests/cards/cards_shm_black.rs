//! Behaviour tests for the black Shadowmoor (SHM) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn power(s: &GameState, id: ObjectId) -> Option<i32> {
    s.power(id)
}

/// Answers a pending trigger-target choice, when there is one.
fn target_trigger(s: &GameState, p: PlayerId, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, vec![target])
    } else {
        s.clone()
    }
}

/// Aphotic Wisps: target creature becomes black and gains fear until end of
/// turn; draw a card.
#[test]
fn aphotic_wisps_blackens_gives_fear_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[APHOTIC_WISPS])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 5)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &APHOTIC_WISPS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Black]);
    assert!(s.has_keyword(bear, Keyword::Fear));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = Scenario::new().unknown_library(P1, 5).add_to(&s);
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Green]);
    assert!(!s.has_keyword(bear, Keyword::Fear));
}

/// Aphotic Wisps: fear means only artifact and/or black creatures can block.
#[test]
fn aphotic_wisps_makes_the_creature_hard_to_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, ASHENMOOR_COHORT])
        .hand(P0, &[APHOTIC_WISPS])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 5)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let cohort = bf(&s, P1, &ASHENMOOR_COHORT);
    let s = settle(&cast(
        &s,
        P0,
        &APHOTIC_WISPS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(cub, bear)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(cohort, bear)]).is_ok());
}

/// Ashenmoor Cohort: +1/+1 as long as you control another black creature.
#[test]
fn ashenmoor_cohort_needs_another_black_creature_of_yours() {
    let stats = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[ASHENMOOR_COHORT])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        let c = bf(&s, P0, &ASHENMOOR_COHORT);
        (power(&s, c), s.toughness(c))
    };
    assert_eq!(stats(&[], &[]), (Some(4), Some(3)));
    assert_eq!(
        stats(&[GRIZZLY_BEARS], &[]),
        (Some(4), Some(3)),
        "not black"
    );
    assert_eq!(
        stats(&[], &[ASHENMOOR_COHORT]),
        (Some(4), Some(3)),
        "not yours"
    );
    assert_eq!(stats(&[ASHENMOOR_COHORT], &[]), (Some(5), Some(4)));
    assert_eq!(stats(&[CINDERBONES], &[]), (Some(5), Some(4)));
}

/// Beseech the Queen: search for a card with mana value no greater than the
/// number of lands you control (monocolored hybrid: {B} or two mana each).
#[test]
fn beseech_the_queen_searches_by_land_count() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BESEECH_THE_QUEEN])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, SWAMP, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BESEECH_THE_QUEEN,
        vec![],
        Payment::from_pool(),
    ));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    let names: Vec<String> = candidates
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(candidates.len(), 2, "{names:?}: Grizzly Bears and Swamp");
    let bear = candidates
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Beseech the Queen: the mana value is 6 whatever it was paid with.
#[test]
fn beseech_the_queen_can_be_paid_with_six_generic_mana() {
    let s = Scenario::new()
        .hand(P0, &[BESEECH_THE_QUEEN])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = cast(&s, P0, &BESEECH_THE_QUEEN, vec![], Payment::from_pool());
    let id = s.stack[0].source_object();
    assert_eq!(s.characteristics(id).unwrap().mana_value(), 6);
    assert!(
        s.characteristics(id)
            .unwrap()
            .colors
            .contains(&Color::Black)
    );
}

/// Blowfly Infestation: whenever a creature dies with a -1/-1 counter on
/// it, put a -1/-1 counter on target creature.
#[test]
fn blowfly_infestation_spreads_the_counter() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLOWFLY_INFESTATION, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &BEAR_CUB, CounterKind::MinusOneMinusOne, 1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = target_trigger(&s, P0, Target::Object(giant));
    let s = settle(&s);
    assert_eq!(s.power(giant), Some(2));
}

/// Blowfly Infestation: no trigger when the creature had no -1/-1 counter.
#[test]
fn blowfly_infestation_ignores_creatures_without_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLOWFLY_INFESTATION, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&s);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.power(giant), Some(3));
}

/// Blowfly Infestation, ruling: the trigger is mandatory and may target the
/// creature's own controller's creatures or any creature.
#[test]
fn blowfly_infestation_triggers_for_either_players_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLOWFLY_INFESTATION, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::MinusOneMinusOne, 1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = target_trigger(&s, P0, Target::Object(giant));
    let s = settle(&s);
    assert_eq!(s.power(giant), Some(2));
}

/// Cinderbones: wither -- damage to creatures is dealt as -1/-1 counters.
#[test]
fn cinderbones_deals_damage_as_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CINDERBONES])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bones = bf(&s, P0, &CINDERBONES);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[bones], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, giant, bones);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.power(giant), Some(2), "a -1/-1 counter, not damage");
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert!(s.find_in_graveyard(P0, &CINDERBONES).is_some());
}

/// Cinderbones: {1}{B}: regenerate.
#[test]
fn cinderbones_regenerates() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CINDERBONES])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bones = bf(&s, P0, &CINDERBONES);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bones)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, bones, "Regenerate");
    let s = resolve_top(&activate(&s, P0, bones, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&s);
    let bones = bf(&s, P0, &CINDERBONES);
    assert!(s.object(bones).unwrap().tapped);
}

/// Cinderhaze Wretch: {T}: target player discards a card, only on your turn.
#[test]
fn cinderhaze_wretch_makes_a_player_discard_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDERHAZE_WRETCH])
        .hand(P1, &[GRIZZLY_BEARS, OPT])
        .build();
    let w = bf(&s, P0, &CINDERHAZE_WRETCH);
    let i = ability_index(&s, w, "discards a card");
    let s =
        resolve_top(&activate(&s, P0, w, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    let card = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![card]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    // Not on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CINDERHAZE_WRETCH])
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let w = bf(&s, P0, &CINDERHAZE_WRETCH);
    let i = ability_index(&s, w, "discards a card");
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, w, i, vec![Target::Player(P1)], Payment::default()).is_err());
}

/// Cinderhaze Wretch: put a -1/-1 counter on it: untap it.
#[test]
fn cinderhaze_wretch_untaps_for_a_counter() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[CINDERHAZE_WRETCH])
        .build();
    let w = bf(&s, P0, &CINDERHAZE_WRETCH);
    let i = ability_index(&s, w, "Untap this creature");
    let s = activate(&s, P0, w, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.power(w), Some(2), "the counter is a cost");
    let s = settle(&s);
    assert!(!s.object(w).unwrap().tapped);
}

/// Cinderhaze Wretch, ruling: if the cost leaves it with 0 toughness it
/// dies before you can untap it.
#[test]
fn cinderhaze_wretch_dies_to_its_own_cost() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[CINDERHAZE_WRETCH])
        .counters(P0, &CINDERHAZE_WRETCH, CounterKind::MinusOneMinusOne, 1)
        .build();
    let w = bf(&s, P0, &CINDERHAZE_WRETCH);
    let i = ability_index(&s, w, "Untap this creature");
    let s = settle(&activate(&s, P0, w, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &CINDERHAZE_WRETCH).is_none());
    assert!(s.find_in_graveyard(P0, &CINDERHAZE_WRETCH).is_some());
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

/// Corrosive Mentor: "Black creatures you control have wither."
#[test]
fn corrosive_mentor_gives_black_creatures_wither() {
    let s = Scenario::new()
        .battlefield(P0, &[CORROSIVE_MENTOR, WALKING_CORPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[WALKING_CORPSE])
        .build();
    let corpse = s.find_on_battlefield(P0, &WALKING_CORPSE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &WALKING_CORPSE).unwrap();
    let mentor = s.find_on_battlefield(P0, &CORROSIVE_MENTOR).unwrap();
    assert!(s.has_keyword(corpse, Keyword::Wither));
    assert!(s.has_keyword(mentor, Keyword::Wither), "it is black itself");
    assert!(!s.has_keyword(bears, Keyword::Wither));
    assert!(!s.has_keyword(theirs, Keyword::Wither));
}

/// Crowd of Cinders: "Fear. Its power and toughness are each equal to the
/// number of black permanents you control."
#[test]
fn crowd_of_cinders_counts_black_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[CROWD_OF_CINDERS, WALKING_CORPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[WALKING_CORPSE])
        .build();
    let crowd = s.find_on_battlefield(P0, &CROWD_OF_CINDERS).unwrap();
    assert!(s.has_keyword(crowd, Keyword::Fear));
    assert_eq!((s.power(crowd), s.toughness(crowd)), (Some(2), Some(2)));
}

/// Disturbing Plot: "Return target creature card from a graveyard to its
/// owner's hand."
#[test]
fn disturbing_plot_returns_a_creature_card_from_any_graveyard() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DISTURBING_PLOT])
            .graveyard(P0, &[SHOCK])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISTURBING_PLOT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());

    let s = build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DISTURBING_PLOT,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Disturbing Plot: conspire copies it.
#[test]
fn disturbing_plot_conspires() {
    let s = Scenario::new()
        .hand(P0, &[DISTURBING_PLOT])
        .battlefield(P0, &[WALKING_CORPSE, WALKING_CORPSE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let corpses = s.find_all_on_battlefield(P0, &WALKING_CORPSE);
    let mut s = cast(
        &s,
        P0,
        &DISTURBING_PLOT,
        vec![Target::Object(bears)],
        Payment {
            additional: vec![AdditionalCost::Conspire(corpses)],
            ..Payment::from_pool()
        },
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(giant)]),
            _ => resolve_top(&s),
        };
    }
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Dusk Urchins: "Whenever this creature attacks or blocks, put a -1/-1
/// counter on it."
#[test]
fn dusk_urchins_gets_a_counter_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DUSK_URCHINS])
        .build();
    let urchins = s.find_on_battlefield(P0, &DUSK_URCHINS).unwrap();
    let s = attack(&s, P0, &[urchins], P1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, urchins), 1);
    assert_eq!((s.power(urchins), s.toughness(urchins)), (Some(3), Some(2)));
}

/// Dusk Urchins ruling: a 1-toughness Urchins that blocks gets its counter,
/// dies, and draws for each -1/-1 counter on it.
#[test]
fn dusk_urchins_dies_on_blocking_and_draws_for_its_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[DUSK_URCHINS])
        .counters(P1, &DUSK_URCHINS, CounterKind::MinusOneMinusOne, 2)
        .unknown_library(P1, 6)
        .unknown_library(P0, 6)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let urchins = s.find_on_battlefield(P1, &DUSK_URCHINS).unwrap();
    let hand_before = s.player(P1).hand.len();
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, urchins, giant);
    // The block trigger, then the death trigger.
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &DUSK_URCHINS).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), hand_before + 3);
}

/// Faerie Macabre: "Discard this card: Exile up to two target cards from
/// graveyards." Usable from hand only; the cards may be in different
/// graveyards.
#[test]
fn faerie_macabre_exiles_from_two_graveyards_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_MACABRE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SOL_RING, HILL_GIANT])
        .build();
    let macabre = s.find_in_hand(P0, &FAERIE_MACABRE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    let i = ability_index(&s, macabre, "Exile up to two");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            macabre,
            i,
            vec![Target::Object(bears), Target::Object(ring)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_none());
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "not targeted"
    );
    assert!(
        s.find_in_graveyard(P0, &FAERIE_MACABRE).is_some(),
        "discarded"
    );
}

#[test]
fn faerie_macabre_does_nothing_on_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[FAERIE_MACABRE])
        .graveyard(P1, &[SOL_RING])
        .build();
    let macabre = s.find_on_battlefield(P0, &FAERIE_MACABRE).unwrap();
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    assert!(s.has_keyword(macabre, Keyword::Flying));
    let i = ability_index(&s, macabre, "Exile up to two");
    assert!(
        activate(
            &s,
            P0,
            macabre,
            i,
            vec![Target::Object(ring)],
            Payment::default()
        )
        .is_err()
    );
}

/// Gloomlance: "Destroy target creature. If that creature was green or
/// white, its controller discards a card."
#[test]
fn gloomlance_makes_green_and_white_creatures_controllers_discard() {
    for (victim, discards) in [
        (GRIZZLY_BEARS, true),
        (ELITE_VANGUARD, true),
        (HILL_GIANT, false),
    ] {
        let s = Scenario::new()
            .hand(P0, &[GLOOMLANCE])
            .battlefield(P1, std::slice::from_ref(&victim))
            .hand(P1, &[FOREST])
            .mana(P0, ManaType::Black, 5)
            .build();
        let target = s.find_on_battlefield(P1, &victim).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GLOOMLANCE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &victim).is_some());
        assert_eq!(s.find_in_hand(P1, &FOREST).is_none(), discards);
    }
}

/// Gloomlance: "its controller" discards, not its owner.
#[test]
fn gloomlance_makes_the_controller_discard() {
    let s = Scenario::new()
        .hand(P0, &[BITING_TETHER, GLOOMLANCE, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let tether = s.find_in_hand(P0, &BITING_TETHER).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            tether,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLOOMLANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_hand(P0, &FOREST).is_none(),
        "the controller discards"
    );
    assert!(s.find_in_hand(P1, &ISLAND).is_some(), "not the owner");
}

/// Hollowborn Barghest: both upkeep triggers have an intervening "if" on an
/// empty hand.
#[test]
fn hollowborn_barghest_drains_on_your_upkeep_with_no_cards() {
    let run = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[HOLLOWBORN_BARGHEST])
            .hand(P0, hand)
            .hand(P1, &[FOREST])
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .build();
        let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
        s.player(P1).life
    };
    assert_eq!(run(&[]), 18);
    assert_eq!(run(&[FOREST]), 20);
}

#[test]
fn hollowborn_barghest_drains_on_an_opponents_upkeep_with_no_cards() {
    let run = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[HOLLOWBORN_BARGHEST])
            .hand(P0, &[FOREST])
            .hand(P1, hand)
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .build();
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
        s.player(P1).life
    };
    assert_eq!(run(&[]), 18);
    assert_eq!(run(&[FOREST]), 20);
}

/// Hollowsage: "Whenever this creature becomes untapped, you may have target
/// player discard a card." Both branches.
#[test]
fn hollowsage_may_make_a_player_discard_when_untapped() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[HOLLOWSAGE])
            .hand(P0, &[CERULEAN_WISPS])
            .hand(P1, &[FOREST])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let sage = s.find_on_battlefield(P0, &HOLLOWSAGE).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CERULEAN_WISPS,
            vec![Target::Object(sage)],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(s.find_in_hand(P1, &FOREST).is_none(), yes);
    }
}

/// Incremental Blight: one, two and three -1/-1 counters on three different
/// creatures; it can't be cast with fewer than three different targets.
#[test]
fn incremental_blight_puts_one_two_and_three_counters() {
    let s = Scenario::new()
        .hand(P0, &[INCREMENTAL_BLIGHT])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[HILL_GIANT, SHIVAN_DRAGON])
        .mana(P0, ManaType::Black, 5)
        .build();
    let a = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let h = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let d = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INCREMENTAL_BLIGHT,
            vec![Target::Object(a), Target::Object(a), Target::Object(h)],
            Payment::from_pool()
        )
        .is_err(),
        "the same creature twice"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &INCREMENTAL_BLIGHT,
        vec![Target::Object(a), Target::Object(h), Target::Object(d)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, a), 1);
    assert_eq!(counters(&s, h), 2);
    assert_eq!(counters(&s, d), 3);
}

#[test]
fn incremental_blight_needs_three_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INCREMENTAL_BLIGHT])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let a = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let h = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INCREMENTAL_BLIGHT,
            vec![Target::Object(a), Target::Object(h)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Loch Korrigan: "{U/B}: +1/+1 until end of turn", payable with either.
#[test]
fn loch_korrigan_pumps_with_blue_or_black() {
    for mana in [ManaType::Blue, ManaType::Black] {
        let s = Scenario::new()
            .battlefield(P0, &[LOCH_KORRIGAN])
            .mana(P0, mana, 1)
            .build();
        let korrigan = s.find_on_battlefield(P0, &LOCH_KORRIGAN).unwrap();
        let i = ability_index(&s, korrigan, "+1/+1");
        let s = resolve_top(&activate(&s, P0, korrigan, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.power(korrigan), Some(2));
    }
}

/// Midnight Banshee: "Wither. At the beginning of your upkeep, put a -1/-1
/// counter on each nonblack creature."
#[test]
fn midnight_banshee_shrinks_nonblack_creatures_on_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[MIDNIGHT_BANSHEE, WALKING_CORPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, WALKING_CORPSE])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let banshee = s.find_on_battlefield(P0, &MIDNIGHT_BANSHEE).unwrap();
    assert!(s.has_keyword(banshee, Keyword::Wither));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let mine = s.find_on_battlefield(P0, &WALKING_CORPSE).unwrap();
    let theirs = s.find_on_battlefield(P1, &WALKING_CORPSE).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(counters(&s, bears), 0, "not the opponent's upkeep");
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, giant), 1);
    assert_eq!(counters(&s, banshee), 0);
    assert_eq!(counters(&s, mine), 0);
    assert_eq!(counters(&s, theirs), 0);
}

/// Polluted Bonds: "Whenever a land an opponent controls enters, that player
/// loses 2 life and you gain 2 life."
#[test]
fn polluted_bonds_drains_when_an_opponents_land_enters() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[POLLUTED_BONDS])
        .hand(P1, &[FOREST])
        .build();
    let s = play_land(&s, P1, &FOREST);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn polluted_bonds_ignores_your_own_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[POLLUTED_BONDS])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Puppeteer Clique: "When this creature enters, put target creature card
/// from an opponent's graveyard onto the battlefield under your control. It
/// gains haste. At the beginning of your next end step, exile it."
#[test]
fn puppeteer_clique_steals_a_creature_for_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[PUPPETEER_CLIQUE])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let own = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUPPETEER_CLIQUE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(own)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an opponent's graveyard"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let stolen = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(stolen, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(
        !exiled_owned_by(&s, P1).is_empty(),
        "exiled, not in a graveyard"
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Rite of Consumption: "As an additional cost to cast this spell, sacrifice
/// a creature. ... damage equal to the sacrificed creature's power to target
/// player or planeswalker. You gain life equal to the damage dealt."
#[test]
fn rite_of_consumption_drains_for_the_sacrificed_power() {
    let s = Scenario::new()
        .hand(P0, &[RITE_OF_CONSUMPTION])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RITE_OF_CONSUMPTION,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature must be sacrificed"
    );
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &RITE_OF_CONSUMPTION,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(giant)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Smolder Initiate: "Whenever a player casts a black spell, you may pay
/// {1}. If you do, target player loses 1 life." Both branches.
#[test]
fn smolder_initiate_pays_one_to_drain() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SMOLDER_INITIATE, SWAMP])
            .hand(P0, &[WALKING_CORPSE])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = cast(&s, P0, &WALKING_CORPSE, vec![], Payment::tap(&[swamp]));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);

    let s = build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = cast(&s, P0, &WALKING_CORPSE, vec![], Payment::tap(&[swamp]));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = pay(&resolve_top(&s), P0, None);
    assert_eq!(s.player(P1).life, 20);
}

/// Splitting Headache, first mode: target player discards two cards.
#[test]
fn splitting_headache_makes_a_player_discard_two() {
    let s = Scenario::new()
        .hand(P0, &[SPLITTING_HEADACHE])
        .hand(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &SPLITTING_HEADACHE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let hand: Vec<ObjectId> = s.player(P1).hand.to_vec();
    let s = choose(&s, P1, vec![hand[0], hand[1]]);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Splitting Headache, second mode: you choose a card from their hand.
#[test]
fn splitting_headache_lets_you_pick_a_card() {
    let s = Scenario::new()
        .hand(P0, &[SPLITTING_HEADACHE])
        .hand(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let s = cast_mode(
        &s,
        P0,
        &SPLITTING_HEADACHE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Wound Reflection: "At the beginning of each end step, each opponent loses
/// life equal to the life they lost this turn."
#[test]
fn wound_reflection_repeats_life_lost_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[WOUND_REFLECTION, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P1).life, 18);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 20, "only opponents");
}

/// Wound Reflection: no life lost, nothing happens; multiple Reflections
/// compound.
#[test]
fn wound_reflections_compound_and_do_nothing_without_a_loss() {
    let s = Scenario::new().battlefield(P0, &[WOUND_REFLECTION]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20);

    let s = Scenario::new()
        .battlefield(P0, &[WOUND_REFLECTION, WOUND_REFLECTION, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&resolve_top(&s));
    // Lost 2; the first loses 2 more (4 total), the second 4 more.
    assert_eq!(s.player(P1).life, 12);
}

fn pay_life_options(s: &GameState, who: PlayerId) -> usize {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseCost { options, .. },
            ..
        }) if *player == who => options.len(),
        other => panic!("{who:?} to pay any amount of life: {other:?}"),
    }
}

fn rats(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == "Rat Token")
        .count()
}

/// Plague of Vermin: "Starting with you, each player may pay any amount of
/// life. Repeat this process until no one pays life. Each player creates a
/// 1/1 black Rat creature token for each 1 life they paid this way."
/// Rulings: you choose first each round; a player who didn't pay in one
/// round may pay in a later one; it stops when no one pays in a round.
#[test]
fn plague_of_vermin_rounds_until_no_one_pays() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUE_OF_VERMIN])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLAGUE_OF_VERMIN,
        vec![],
        Payment::from_pool(),
    ));
    // Round one: you pay 3, the opponent nothing.
    assert_eq!(pay_life_options(&s, P0), 20);
    let s = option(&s, P0, 2);
    let decline = |s: &GameState, who| option(s, who, pay_life_options(s, who));
    let s = decline(&s, P1);
    // Round two: you decline, the opponent pays 4.
    let s = decline(&s, P0);
    let s = option(&s, P1, 3);
    // Round three: nobody pays.
    let s = decline(&s, P0);
    let s = decline(&s, P1);
    assert!(s.pending.is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 16));
    assert_eq!((rats(&s, P0), rats(&s, P1)), (3, 4));
}

/// If no one pays in the first round, nothing happens.
#[test]
fn plague_of_vermin_nobody_pays() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUE_OF_VERMIN])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLAGUE_OF_VERMIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, pay_life_options(&s, P0));
    let s = option(&s, P1, pay_life_options(&s, P1));
    assert!(s.pending.is_none());
    assert_eq!((rats(&s, P0), rats(&s, P1)), (0, 0));
}
