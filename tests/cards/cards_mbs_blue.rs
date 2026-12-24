//! Behaviour tests for the blue Mirrodin Besieged (MBS) cards.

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

/// Answers an "order these cards" decision with the cards as listed.
fn order_as_listed(s: &GameState, player: PlayerId) -> GameState {
    match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, player, cards),
        _ => s.clone(),
    }
}

/// Blue Sun's Zenith: "Target player draws X cards. Shuffle Blue Sun's Zenith
/// into its owner's library."
#[test]
fn blue_suns_zenith_draws_x_and_shuffles_itself_away() {
    let s = Scenario::new()
        .hand(P0, &[BLUE_SUNS_ZENITH])
        .library(P1, &[ISLAND, FOREST, ISLAND, FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BLUE_SUNS_ZENITH,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2, "shuffled into its owner's");
    assert!(s.find_in_graveyard(P0, &BLUE_SUNS_ZENITH).is_none());
}

/// Consecrated Sphinx: "Whenever an opponent draws a card, you may draw two
/// cards." Once per card drawn; yes or no each time.
#[test]
fn consecrated_sphinx_draws_two_for_each_opponent_draw() {
    let s = Scenario::new()
        .hand(P0, &[BLUE_SUNS_ZENITH])
        .battlefield(P0, &[CONSECRATED_SPHINX])
        .library(P1, &[ISLAND, FOREST, ISLAND])
        .library(P0, &[ISLAND, FOREST, ISLAND, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = cast_x(
        &s,
        P0,
        &BLUE_SUNS_ZENITH,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    let c = resolve_top(&c);
    let first = resolve_top(&option(&c, P0, 1));
    let second = option(&first, P0, 0);
    assert_eq!(
        second.player(P0).hand.len(),
        2,
        "one trigger paid, one declined"
    );
}

/// Corrupted Conscience: "You control enchanted creature. Enchanted creature
/// has infect."
#[test]
fn corrupted_conscience_steals_and_gives_infect() {
    let s = Scenario::new()
        .hand(P0, &[CORRUPTED_CONSCIENCE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORRUPTED_CONSCIENCE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.has_keyword(giant, Keyword::Infect));
}

/// Cryptoplasm: "At the beginning of your upkeep, you may have this creature
/// become a copy of another target creature, except it has this ability."
#[test]
fn cryptoplasm_copies_a_creature_and_keeps_its_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CRYPTOPLASM])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let crypto = s.find_on_battlefield(P0, &CRYPTOPLASM).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep
            && s.turn.active_player == P0
            && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert_eq!(
        (yes.power(crypto), yes.toughness(crypto)),
        (Some(4), Some(4))
    );
    assert!(yes.has_keyword(crypto, Keyword::Flying));
    assert!(
        yes.abilities_of(crypto)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    );
    let no = option(&s, P0, 0);
    assert_eq!(no.power(crypto), Some(2));
}

/// Distant Memories: "Search your library for a card, exile it, then shuffle.
/// Any opponent may have you put that card into your hand. If no player does,
/// you draw three cards."
#[test]
fn distant_memories_lets_the_opponent_choose() {
    let s = Scenario::new()
        .hand(P0, &[DISTANT_MEMORIES])
        .library(P0, &[ISLAND, SERRA_ANGEL, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &DISTANT_MEMORIES,
        vec![],
        Payment::from_pool(),
    ));
    let angel = find_in_library(&c, P0, &SERRA_ANGEL).unwrap();
    let c = choose(&c, P0, vec![angel]);
    let to_hand = option(&c, P1, 0);
    assert!(to_hand.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let draw = option(&c, P1, 1);
    assert_eq!(draw.player(P0).hand.len(), 3);
    assert!(
        draw.find_in_hand(P0, &SERRA_ANGEL).is_none(),
        "stays exiled"
    );
}

/// Fuel for the Cause: "Counter target spell, then proliferate."
#[test]
fn fuel_for_the_cause_counters_and_proliferates() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FUEL_FOR_THE_CAUSE])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let c = act(&c, GameAction::pass(P1));
    let spell = spell_at(&c, 0);
    let c = cast(
        &c,
        P0,
        &FUEL_FOR_THE_CAUSE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    let c = choose_targets(&c, P0, vec![Target::Object(giant)]);
    assert!(
        c.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
    assert_eq!(
        c.object(giant)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Mirran Spy: "Flying. Whenever you cast an artifact spell, you may untap
/// target creature."
#[test]
fn mirran_spy_untaps_a_creature_when_you_cast_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRAN_SPY])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let spy = s.find_on_battlefield(P0, &MIRRAN_SPY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(spy, Keyword::Flying));
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let c = choose_targets(&c, P0, vec![Target::Object(bears)]);
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert!(!yes.object(bears).unwrap().tapped);
    let no = option(&c, P0, 0);
    assert!(no.object(bears).unwrap().tapped);
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1, "no trigger for a creature spell");
}

/// Mitotic Manipulation: "Look at the top seven cards of your library. You may
/// put one of those cards onto the battlefield if it has the same name as a
/// permanent. Put the rest on the bottom of your library in any order."
#[test]
fn mitotic_manipulation_finds_a_card_sharing_a_permanents_name() {
    let s = Scenario::new()
        .hand(P0, &[MITOTIC_MANIPULATION])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(
            P0,
            &[
                ISLAND,
                GRIZZLY_BEARS,
                HILL_GIANT,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &MITOTIC_MANIPULATION,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&c, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&c, P0, &HILL_GIANT).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears, giant]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only one"
    );
    let c = choose(&c, P0, vec![giant]);
    let c = order_as_listed(&c, P0);
    assert!(c.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(c.player(P0).library.len(), 7);
}

/// Neurok Commando: "Shroud. Whenever this creature deals combat damage to a
/// player, you may draw a card."
#[test]
fn neurok_commando_draws_when_it_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[NEUROK_COMMANDO])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let commando = s.find_on_battlefield(P0, &NEUROK_COMMANDO).unwrap();
    assert!(s.has_keyword(commando, Keyword::Shroud));
    let s = resolve_top(&hit_unblocked(&s, commando));
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 1);
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 0);
}

/// Oculus: "When this creature dies, you may draw a card."
#[test]
fn oculus_may_draw_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[OCULUS])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let oculus = s.find_on_battlefield(P0, &OCULUS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(oculus)],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 1);
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 0);
}

/// Quicksilver Geyser: "Return up to two target nonland permanents to their
/// owners' hands."
#[test]
fn quicksilver_geyser_bounces_up_to_two_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[QUICKSILVER_GEYSER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &QUICKSILVER_GEYSER,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let two = resolve_top(&cast(
        &s,
        P0,
        &QUICKSILVER_GEYSER,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(two.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(two.find_in_hand(P1, &HILL_GIANT).is_some());
    let one = resolve_top(&cast(
        &s,
        P0,
        &QUICKSILVER_GEYSER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(one.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Serum Raker: "Flying. When this creature dies, each player discards a
/// card."
#[test]
fn serum_raker_makes_each_player_discard_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SERUM_RAKER])
        .hand(P0, &[ISLAND, FOREST, LIGHTNING_BOLT])
        .hand(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let raker = s.find_on_battlefield(P0, &SERUM_RAKER).unwrap();
    assert!(s.has_keyword(raker, Keyword::Flying));
    let c = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(raker)],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let hand0 = c.player(P0).hand.clone();
    let c = choose(&c, P0, hand0[..1].to_vec());
    let hand1 = c.player(P1).hand.clone();
    let c = choose(&c, P1, hand1[..1].to_vec());
    assert_eq!(c.player(P0).hand.len(), 1);
    assert_eq!(c.player(P1).hand.len(), 1);
}

/// Spire Serpent: "Defender. Metalcraft - As long as you control three or more
/// artifacts, this creature gets +2/+2 and can attack as though it didn't have
/// defender."
#[test]
fn spire_serpent_attacks_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![SPIRE_SERPENT];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new().battlefield(P0, &mine).build()
    };
    let s = build(3);
    let serpent = s.find_on_battlefield(P0, &SPIRE_SERPENT).unwrap();
    assert_eq!((s.power(serpent), s.toughness(serpent)), (Some(5), Some(7)));
    let a = to_declare_attackers(&s);
    assert!(try_declare_attack(&a, P0, &[serpent], P1).is_ok());
    let s = build(2);
    let serpent = s.find_on_battlefield(P0, &SPIRE_SERPENT).unwrap();
    assert_eq!(s.power(serpent), Some(3));
    let a = to_declare_attackers(&s);
    assert!(try_declare_attack(&a, P0, &[serpent], P1).is_err());
}

/// Steel Sabotage: "Choose one - Counter target artifact spell; or return
/// target artifact to its owner's hand."
#[test]
fn steel_sabotage_counters_an_artifact_spell_or_bounces_an_artifact() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SOL_RING])
        .hand(P0, &[STEEL_SABOTAGE])
        .mana(P1, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let c = cast(&s, P1, &SOL_RING, vec![], Payment::from_pool());
    let c = act(&c, GameAction::pass(P1));
    let spell = spell_at(&c, 0);
    let c = cast_mode(
        &c,
        P0,
        &STEEL_SABOTAGE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
        Some(0),
    );
    let c = settle(&c);
    assert!(c.find_in_graveyard(P1, &SOL_RING).is_some(), "countered");
    let b = Scenario::new()
        .hand(P0, &[STEEL_SABOTAGE])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ring = b.find_on_battlefield(P1, &SOL_RING).unwrap();
    let b = resolve_top(&cast_mode(
        &b,
        P0,
        &STEEL_SABOTAGE,
        vec![Target::Object(ring)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(b.find_in_hand(P1, &SOL_RING).is_some());
}

/// Treasure Mage: "When this creature enters, you may search your library for
/// an artifact card with mana value 6 or greater."
#[test]
fn treasure_mage_fetches_an_expensive_artifact() {
    let s = Scenario::new()
        .hand(P0, &[TREASURE_MAGE])
        .library(P0, &[SOL_RING, DARKSTEEL_SENTINEL, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = resolve_top(&cast(&s, P0, &TREASURE_MAGE, vec![], Payment::from_pool()));
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    let ring = find_in_library(&yes, P0, &SOL_RING).unwrap();
    assert!(
        apply(
            &yes,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![ring]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 1 isn't offered"
    );
    let sentinel = find_in_library(&yes, P0, &DARKSTEEL_SENTINEL).unwrap();
    let yes = choose(&yes, P0, vec![sentinel]);
    assert!(yes.find_in_hand(P0, &DARKSTEEL_SENTINEL).is_some());
}

/// Turn the Tide: "Creatures your opponents control get -2/-0 until end of
/// turn." Ruling: only those there when it resolves.
#[test]
fn turn_the_tide_shrinks_opposing_creatures() {
    let s = Scenario::new()
        .hand(P0, &[TURN_THE_TIDE, MEMNITE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &TURN_THE_TIDE, vec![], Payment::from_pool()));
    assert_eq!(s.power(giant), Some(1));
    assert_eq!(s.power(bears), Some(2));
}

/// Vedalken Anatomist: "{2}{U}, {T}: Put a -1/-1 counter on target creature.
/// You may tap or untap that creature."
#[test]
fn vedalken_anatomist_shrinks_and_taps_or_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[VEDALKEN_ANATOMIST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let anatomist = s.find_on_battlefield(P0, &VEDALKEN_ANATOMIST).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, anatomist, "Put a -1/-1 counter");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            anatomist,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.power(giant), Some(2));
    // "You may": yes, then tap (the first choice).
    let yes = option(&c, P0, 1);
    let tapped = option(&yes, P0, 0);
    assert!(tapped.object(giant).unwrap().tapped);
    let no = option(&c, P0, 0);
    assert!(!no.object(giant).unwrap().tapped);
}

/// Vedalken Infuser: "At the beginning of your upkeep, you may put a charge
/// counter on target artifact." Ruling: any artifact.
#[test]
fn vedalken_infuser_charges_an_artifact_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[VEDALKEN_INFUSER])
        .battlefield(P1, &[SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep
            && s.turn.active_player == P0
            && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let charge = CounterKind::Named("charge".to_string());
    let yes = option(&s, P0, 1);
    assert_eq!(yes.object(ring).unwrap().counter(&charge), 1);
    let no = option(&s, P0, 0);
    assert_eq!(no.object(ring).unwrap().counter(&charge), 0);
}
