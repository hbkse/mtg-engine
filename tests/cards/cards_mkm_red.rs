//! Behaviour tests for the red Murders at Karlov Manor (MKM) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn collecting(cards: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::CollectEvidence(cards)],
        ..Payment::default()
    }
}

/// Connecting the Dots: "Whenever a creature you control attacks, exile the
/// top card of your library face down." and "{1}{R}, Discard your hand,
/// Sacrifice this enchantment: Put all cards exiled with this enchantment
/// into their owners' hands."
#[test]
fn connecting_the_dots_hides_a_card_per_attacker_and_returns_them() {
    let s = Scenario::new()
        .battlefield(P0, &[CONNECTING_THE_DOTS, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .build();
    let dots = s.find_on_battlefield(P0, &CONNECTING_THE_DOTS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub, bears], P1);
    assert_eq!(s.stack.len(), 2, "one trigger per attacker");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.exile.len(), 2);
    for id in &s.exile {
        assert!(s.object(*id).unwrap().face_down);
        assert!(!s.visible_to(*id, P0), "you can't look at it");
    }
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let index = ability_index(&s, dots, "Discard your hand");
    let s = resolve_top(&activate(&s, P0, dots, index, vec![], Payment::tap(&mountains)).unwrap());
    assert!(s.find_on_battlefield(P0, &CONNECTING_THE_DOTS).is_none());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some(), "discarded");
    assert!(s.exile.is_empty());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Expose the Culprit, first mode: "Turn target face-down creature face up."
#[test]
fn expose_the_culprit_turns_a_face_down_creature_face_up() {
    let s = Scenario::new()
        .hand(P0, &[DEFENESTRATED_PHANTOM, EXPOSE_THE_CULPRIT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_hand(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let disguise = Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let expose = s.find_in_hand(P0, &EXPOSE_THE_CULPRIT).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, expose)
            .targets(vec![Target::Object(id)])
            .modes(vec![0])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(!s.object(id).unwrap().face_down);
    assert_eq!(s.power(id), Some(4));
}

/// Expose the Culprit, second mode: "Exile any number of face-up creatures
/// you control with disguise in a face-down pile, shuffle that pile, then
/// cloak them." A creature without disguise can't be chosen; the chosen
/// ones come back as cloaked 2/2s with ward {2}.
#[test]
fn expose_the_culprit_cloaks_face_up_creatures_with_disguise() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFENESTRATED_PHANTOM, FUGITIVE_CODEBREAKER, BEAR_CUB])
        .hand(P0, &[EXPOSE_THE_CULPRIT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let phantom = s.find_on_battlefield(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let breaker = s.find_on_battlefield(P0, &FUGITIVE_CODEBREAKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let expose = s.find_in_hand(P0, &EXPOSE_THE_CULPRIT).unwrap();
    // Fugitive Codebreaker's prowess trigger, then the spell.
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, expose)
            .modes(vec![1])
            .payment(Payment::from_pool())
            .build(),
    ));
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![phantom, breaker]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let cloaked: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().face_down)
        .collect();
    assert_eq!(cloaked.len(), 2);
    for id in cloaked {
        assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
        assert_eq!(s.abilities_of(id), vec![Ability::ward("{2}", 0)]);
    }
}

/// Fugitive Codebreaker: "Disguise {5}{R}. This cost is reduced by {1} for
/// each instant and sorcery card in your graveyard." and "When this
/// creature is turned face up, discard your hand, then draw three cards."
#[test]
fn fugitive_codebreaker_turns_up_cheaper_and_rummages_its_hand() {
    let s = Scenario::new()
        .hand(P0, &[FUGITIVE_CODEBREAKER, FOREST, MURDER])
        .graveyard(P0, &[SHOCK, LIGHTNING_BOLT, FOREST])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 7)
        .build();
    let card = s.find_in_hand(P0, &FUGITIVE_CODEBREAKER).unwrap();
    let disguise = Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    };
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card).payment(disguise.clone()).build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let ways = mtg_engine::queries::face_up_options(&s, P0);
    assert_eq!(ways[0].cost, "{3}{R}", "two instants and sorceries");
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(disguise).build(),
    );
    assert!(s.player(P0).mana_pool.is_empty(), "{{3}} then {{3}}{{R}}");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_hand(P0, &MURDER).is_none());
    assert!(s.player(P0).graveyard.len() >= 5);
}

/// Incinerator of the Guilty: "Whenever this creature deals combat damage
/// to a player, you may collect evidence X. When you do, this creature
/// deals X damage to each creature and planeswalker that player
/// controls."
#[test]
fn incinerator_of_the_guilty_burns_that_players_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[INCINERATOR_OF_THE_GUILTY, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[MURDER, SHOCK])
        .build();
    let dragon = s
        .find_on_battlefield(P0, &INCINERATOR_OF_THE_GUILTY)
        .unwrap();
    let s = hit_unblocked(&s, dragon);
    assert_eq!(s.player(P1).life, 14);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Number { max, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected X, got {:?}", s.pending);
    };
    assert_eq!(*max, Some(4), "the graveyard's total mana value");
    let s = option(&s, P0, 2);
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let s = resolve_top(&pay(&s, P0, Some(collecting(vec![murder]))));
    assert_eq!(s.player(P1).life, 14, "not the player");
    assert!(
        s.permanents()
            .all(|o| !(o.controller == P1 && o.card.oracle_id == Some(BEAR_CUB))),
        "their Bear Cub died"
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some(), "not yours");
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Lamplight Phoenix: "When this creature dies, you may exile it and
/// collect evidence 4. If you do, return this card to the battlefield
/// tapped."
#[test]
fn lamplight_phoenix_returns_by_collecting_evidence() {
    let s = Scenario::new()
        .battlefield(P0, &[LAMPLIGHT_PHOENIX])
        .graveyard(P0, &[MURDER, SHOCK])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .active_player(P1)
        .build();
    let phoenix = s.find_on_battlefield(P0, &LAMPLIGHT_PHOENIX).unwrap();
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(phoenix)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let murder = s.find_in_graveyard(P0, &MURDER).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_graveyard(P0, &LAMPLIGHT_PHOENIX).is_some());
    let back = pay(&s, P0, Some(collecting(vec![murder, shock])));
    let phoenix = back.find_on_battlefield(P0, &LAMPLIGHT_PHOENIX).unwrap();
    assert!(back.object(phoenix).unwrap().tapped);
    assert!(back.player(P0).graveyard.is_empty());
}

/// Case of the Burning Masks: "When this Case enters, it deals 3 damage to
/// target creature an opponent controls. To solve — Three or more sources
/// you controlled dealt damage this turn." The Case and Shock are two
/// sources; Prodigal Pyromancer's ping makes three.
#[test]
fn case_of_the_burning_masks_burns_and_solves_with_three_sources() {
    let run = |ping: bool| {
        let s = Scenario::new()
            .hand(P0, &[CASE_OF_THE_BURNING_MASKS, SHOCK])
            .battlefield(P0, &[PRODIGAL_PYROMANCER])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 4)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CASE_OF_THE_BURNING_MASKS,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "3 damage");
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = if ping {
            let pyro = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
            resolve_top(
                &activate(
                    &s,
                    P0,
                    pyro,
                    0,
                    vec![Target::Player(P1)],
                    Payment::default(),
                )
                .unwrap(),
            )
        } else {
            s
        };
        let case = s
            .find_on_battlefield(P0, &CASE_OF_THE_BURNING_MASKS)
            .unwrap();
        is_solved(&through_end_step(&s), case)
    };
    assert!(!run(false), "two sources");
    assert!(run(true), "three sources");
}

/// Case of the Burning Masks: "Solved — Sacrifice this Case: Exile the top
/// three cards of your library. Choose one of them. You may play that card
/// this turn."
#[test]
fn case_of_the_burning_masks_exiles_three_and_plays_one_once_solved() {
    let build = |solved: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_BURNING_MASKS])
            .library(P0, &[FOREST, BEAR_CUB, ISLAND, MOUNTAIN]);
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_BURNING_MASKS);
        }
        sc.build()
    };
    let s = build(false);
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_BURNING_MASKS)
        .unwrap();
    let i = ability_index(&s, case, "Exile the top three");
    assert!(activate(&s, P0, case, i, vec![], Payment::default()).is_err());

    let s = build(true);
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_BURNING_MASKS)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, case, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.exile.len(), 3);
    let forest = exiled(&s, &FOREST);
    let island = exiled(&s, &ISLAND);
    let s = choose(&s, P0, vec![forest]);
    let land = |s: &GameState, card| {
        apply(
            s,
            GameAction::play_land(P0, card).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(land(&s, island).is_err(), "only the chosen card");
    let s = land(&s, forest).unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Case of the Crimson Pulse: "When this Case enters, discard a card, then
/// draw two cards. To solve — You have no cards in hand." With the hand
/// emptied it solves; holding a card, it doesn't.
#[test]
fn case_of_the_crimson_pulse_rummages_and_solves_with_an_empty_hand() {
    let s = Scenario::new()
        .hand(P0, &[CASE_OF_THE_CRIMSON_PULSE, FOREST])
        .library(P0, &[ISLAND, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CASE_OF_THE_CRIMSON_PULSE,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "discarded");
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_CRIMSON_PULSE)
        .unwrap();
    assert!(!is_solved(&through_end_step(&s), case), "two cards in hand");

    let empty = Scenario::new()
        .battlefield(P0, &[CASE_OF_THE_CRIMSON_PULSE])
        .build();
    let case = empty
        .find_on_battlefield(P0, &CASE_OF_THE_CRIMSON_PULSE)
        .unwrap();
    assert!(is_solved(&through_end_step(&empty), case));
}

/// Case of the Crimson Pulse: "Solved — At the beginning of your upkeep,
/// discard your hand, then draw two cards." Only once solved.
#[test]
fn case_of_the_crimson_pulse_refills_the_hand_in_the_upkeep_once_solved() {
    let run = |solved: bool| {
        let mut sc = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[CASE_OF_THE_CRIMSON_PULSE])
            .hand(P0, &[FOREST, FOREST, FOREST])
            .library(P0, &[ISLAND, MOUNTAIN, PLAINS])
            .unknown_library(P1, 3);
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_CRIMSON_PULSE);
        }
        let s = advance_until(&sc.build(), |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.priority.is_some()
        });
        let mut s = s;
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    let s = run(false);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.player(P0).graveyard.is_empty());
    let s = run(true);
    assert_eq!(s.player(P0).graveyard.len(), 3, "discarded the hand");
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
}

fn clues(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Clue Token")
        .count()
}

/// The Chase Is On: "Target creature gets +3/+0 and gains first strike until
/// end of turn. Investigate."
#[test]
fn the_chase_is_on_pumps_gives_first_strike_and_investigates() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[THE_CHASE_IS_ON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_CHASE_IS_ON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(5), "any creature, +3/+0");
    assert_eq!(s.toughness(bears), Some(2));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(clues(&s, P0), 1, "you investigate");
    assert_eq!(clues(&s, P1), 0);
}

/// Galvanize: "Galvanize deals 3 damage to target creature. If you've drawn
/// two or more cards this turn, Galvanize deals 5 damage to that creature
/// instead."
#[test]
fn galvanize_deals_five_after_drawing_two_cards() {
    let run = |draw_first: bool| {
        let s = Scenario::new()
            .battlefield(P1, &[COLOSSUS_OF_SARDIA])
            .hand(P0, &[GALVANIZE, QUICK_STUDY])
            .library(P0, &[FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let colossus = s.find_on_battlefield(P1, &COLOSSUS_OF_SARDIA).unwrap();
        let s = if draw_first {
            let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
            assert_eq!(s.player(P0).hand.len(), 3, "drew two");
            s
        } else {
            s
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &GALVANIZE,
            vec![Target::Object(colossus)],
            Payment::from_pool(),
        ));
        s.object(colossus).unwrap().damage
    };
    assert_eq!(run(false), 3);
    assert_eq!(run(true), 5);
}

/// Felonious Rage: "Target creature you control gets +2/+0 and gains haste
/// until end of turn. When that creature dies this turn, create a 2/2 white
/// and blue Detective creature token." An opponent's creature isn't a legal
/// target; if it doesn't die, there is no Detective.
#[test]
fn felonious_rage_makes_a_detective_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FELONIOUS_RAGE, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FELONIOUS_RAGE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FELONIOUS_RAGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let detectives = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Detective Token")
            .count()
    };
    assert_eq!(detectives(&s), 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&s);
    assert_eq!(detectives(&s), 1, "the delayed trigger resolved");
}

/// Caught Red-Handed: "This spell can't be countered. Gain control of target
/// creature until end of turn. Untap that creature. It gains haste until end
/// of turn. Suspect it."
#[test]
fn caught_red_handed_steals_untaps_hastes_and_suspects() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[CAUGHT_RED_HANDED])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAUGHT_RED_HANDED,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let o = s.object(giant).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(o.suspected);
    assert!(s.has_keyword(giant, Keyword::Haste));
    assert!(s.has_keyword(giant, Keyword::Menace));
}

/// Caught Red-Handed can't be countered: Counterspell resolves without
/// effect and the creature is still stolen.
#[test]
fn caught_red_handed_cant_be_countered() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CAUGHT_RED_HANDED])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Red, 5)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &CAUGHT_RED_HANDED,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.stack.is_empty());
    assert_eq!(s.object(giant).unwrap().controller, P0, "not countered");
}

/// Demand Answers: "As an additional cost to cast this spell, sacrifice an
/// artifact or discard a card. Draw two cards." Either pays; neither is
/// refused.
#[test]
fn demand_answers_sacrifices_an_artifact_or_discards_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .hand(P0, &[DEMAND_ANSWERS, FOREST])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let paying = |extra: AdditionalCost| Payment {
        additional: vec![extra],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(&s, P0, &DEMAND_ANSWERS, vec![], Payment::from_pool()).is_err(),
        "needs the additional cost"
    );
    let a = resolve_top(&cast(
        &s,
        P0,
        &DEMAND_ANSWERS,
        vec![],
        paying(AdditionalCost::Sacrifice(ring)),
    ));
    assert!(a.find_on_battlefield(P0, &SOL_RING).is_none());
    assert_eq!(a.player(P0).hand.len(), 3, "Forest and two drawn");
    let b = resolve_top(&cast(
        &s,
        P0,
        &DEMAND_ANSWERS,
        vec![],
        paying(AdditionalCost::Discard(forest)),
    ));
    assert!(b.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(b.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(b.player(P0).hand.len(), 2, "two drawn");
}

/// Suspicious Detonation: "This spell costs {3} less to cast if you've
/// sacrificed an artifact this turn. This spell can't be countered.
/// Suspicious Detonation deals 4 damage to target creature."
#[test]
fn suspicious_detonation_is_cheaper_after_sacrificing_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIFE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SUSPICIOUS_DETONATION])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let knife = s.find_on_battlefield(P0, &KNIFE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SUSPICIOUS_DETONATION,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "full price is {{4}}{{R}}"
    );
    let i = ability_index(&s, knife, "Sacrifice this Equipment");
    let s = resolve_top(&activate(&s, P0, knife, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUSPICIOUS_DETONATION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "4 damage");
    assert_eq!(s.player(P0).mana_pool.total(), 0, "paid {{1}}{{R}}");
}

/// Torch the Witness: "deals twice X damage to target creature. If excess
/// damage was dealt to that creature this way, investigate."
#[test]
fn torch_the_witness_investigates_only_on_excess_damage() {
    let run = |x: u32| {
        let s = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[TORCH_THE_WITNESS])
            .mana(P0, ManaType::Red, 1 + x)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &TORCH_THE_WITNESS,
            vec![Target::Object(bears)],
            x,
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
        clues(&s, P0)
    };
    assert_eq!(run(1), 0, "exactly lethal");
    assert_eq!(run(2), 1, "4 damage to a 2/2");
}

/// A "{0}" instant that suspects (or stops suspecting) its target creature,
/// to set up positions the cards under test react to.
fn suspect_spell(id: &str, suspected: bool) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Suspect {
            what: Objects::Target(0),
            suspected,
        },
    )
}

fn disguise_payment() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    }
}

/// Anzrag's Rampage: "Destroy all artifacts you don't control, then exile
/// the top X cards of your library, where X is the number of artifacts that
/// were put into graveyards from the battlefield this turn. You may put a
/// creature card exiled this way onto the battlefield. It gains haste.
/// Return it to your hand at the beginning of the next end step."
#[test]
fn anzrags_rampage_destroys_artifacts_and_borrows_a_creature_for_the_turn() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[MIND_STONE, JUGGERNAUT, ICY_MANIPULATOR])
            .hand(P0, &[ANZRAGS_RAMPAGE])
            .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK, FOREST, FOREST])
            .library(P1, &[FOREST, FOREST])
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let s = resolve_top(&cast(
        &build(),
        P0,
        &ANZRAGS_RAMPAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &SOL_RING).is_some(),
        "yours stays"
    );
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_none());
    assert!(s.find_on_battlefield(P1, &JUGGERNAUT).is_none());
    assert!(s.find_on_battlefield(P1, &ICY_MANIPULATOR).is_none());
    assert_eq!(s.exile.len(), 3, "X is 3: the artifacts destroyed");
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));

    // Declined: the cards stay exiled.
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(declined.exile.len(), 3);

    // Put the Hill Giant (not the Bears) onto the battlefield: haste now,
    // back in hand at the end step.
    let s = option(&s, P0, 1);
    let giant = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(HILL_GIANT))
        .unwrap();
    let s = choose(&s, P0, vec![giant]);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Haste));
    // "It gains haste" has no duration: not until end of turn.
    assert!(s.continuous_effects.iter().any(
        |e| e.affected.contains(&giant) && e.duration == mtg_engine::state::Duration::Permanent
    ));
    assert_eq!(s.exile.len(), 2, "the other cards stay exiled");
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some(), "returned");
    assert_eq!(s.exile.len(), 2);
}

/// Anzrag's Rampage with exactly one creature card among the exiled ones
/// has no choice of card to make: only whether to put it onto the
/// battlefield.
#[test]
fn anzrags_rampage_puts_a_lone_creature_card_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[ANZRAGS_RAMPAGE])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANZRAGS_RAMPAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.exile.is_empty());
}

/// Anzrag's Rampage with no artifacts to destroy exiles nothing, and no
/// creature card among the exiled ones means nothing to put onto the
/// battlefield.
#[test]
fn anzrags_rampage_with_no_artifacts_exiles_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ANZRAGS_RAMPAGE])
        .battlefield(P0, &[SOL_RING])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANZRAGS_RAMPAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.exile.is_empty());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Bolrac-Clan Basher: "Double strike, trample. Disguise {3}{R}{R}."
/// Face down it's a 2/2 with ward {2}; turned face up it's a 3/2 with both.
#[test]
fn bolrac_clan_basher_is_a_2_2_face_down_and_a_double_striker_face_up() {
    let s = Scenario::new()
        .hand(P0, &[BOLRAC_CLAN_BASHER])
        .mana(P0, ManaType::Red, 8)
        .build();
    let card = s.find_in_hand(P0, &BOLRAC_CLAN_BASHER).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(disguise_payment())
            .build(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    assert!(!s.has_keyword(id, Keyword::DoubleStrike));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(disguise_payment())
            .build(),
    );
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(2)));
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
    assert!(s.has_keyword(id, Keyword::Trample));
    assert!(
        s.player(P0).mana_pool.is_empty(),
        "{{3}} then {{3}}{{R}}{{R}}"
    );
}

/// Offender at Large: "When this creature enters or is turned face up, up
/// to one target creature gets +2/+0 until end of turn." Cast face up, the
/// enters trigger; cast face down, turning it up triggers; "up to one"
/// allows no target.
#[test]
fn offender_at_large_pumps_when_it_enters_and_when_turned_face_up() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OFFENDER_AT_LARGE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OFFENDER_AT_LARGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));

    // Face down: no enters trigger; turning it face up triggers.
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OFFENDER_AT_LARGE])
        .mana(P0, ManaType::Red, 8)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &OFFENDER_AT_LARGE).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(disguise_payment())
            .build(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert_eq!(
        s.power(bears),
        Some(2),
        "a face-down permanent has no trigger"
    );
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(disguise_payment())
            .build(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(id), Some(5));
}

/// Offender at Large's target is optional.
#[test]
fn offender_at_large_can_choose_no_target() {
    let s = Scenario::new()
        .hand(P0, &[OFFENDER_AT_LARGE])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OFFENDER_AT_LARGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
}

/// Pyrotechnic Performer: "Whenever this creature or another creature you
/// control is turned face up, that creature deals damage equal to its power
/// to each opponent." Its own turning face up (3 power) and another
/// creature of yours (Bolrac, 3 power face up); an opponent's creature
/// turned face up doesn't trigger it.
#[test]
fn pyrotechnic_performer_burns_for_each_creature_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[PYROTECHNIC_PERFORMER, BOLRAC_CLAN_BASHER])
        .mana(P0, ManaType::Red, 14)
        .build();
    let performer = s.find_in_hand(P0, &PYROTECHNIC_PERFORMER).unwrap();
    let bolrac = s.find_in_hand(P0, &BOLRAC_CLAN_BASHER).unwrap();
    let down = |s: &GameState, card| {
        resolve_top(&act(
            s,
            GameAction::cast(P0, card)
                .payment(disguise_payment())
                .build(),
        ))
    };
    let s = down(&s, performer);
    let performer_id = *s.battlefield.last().unwrap();
    let s = down(&s, bolrac);
    let bolrac_id = *s.battlefield.last().unwrap();
    assert_eq!(s.player(P1).life, 20);
    // Another creature turned face up: Bolrac's power is 3.
    let s = act(
        &s,
        GameAction::turn_face_up(P0, bolrac_id)
            .payment(disguise_payment())
            .build(),
    );
    assert!(
        s.stack.is_empty(),
        "face down, the Performer has no ability"
    );
    assert_eq!(s.player(P1).life, 20);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, performer_id)
            .payment(disguise_payment())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "its own power: 3");
}

/// Pyrotechnic Performer face up sees another creature turned face up.
#[test]
fn pyrotechnic_performer_sees_another_creature_turned_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROTECHNIC_PERFORMER])
        .hand(P0, &[BOLRAC_CLAN_BASHER])
        .mana(P0, ManaType::Red, 8)
        .build();
    let card = s.find_in_hand(P0, &BOLRAC_CLAN_BASHER).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(disguise_payment())
            .build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(disguise_payment())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "Bolrac's power, not the Performer's");
}

/// Pyrotechnic Performer's ruling: a creature turned face up that leaves
/// before the trigger resolves still deals damage equal to its power as it
/// last existed.
#[test]
fn pyrotechnic_performer_uses_a_dead_creatures_last_known_power() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROTECHNIC_PERFORMER])
        .hand(P0, &[BOLRAC_CLAN_BASHER, SHOCK])
        .mana(P0, ManaType::Red, 10)
        .build();
    let card = s.find_in_hand(P0, &BOLRAC_CLAN_BASHER).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(disguise_payment())
            .build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id)
            .payment(disguise_payment())
            .build(),
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BOLRAC_CLAN_BASHER).is_none());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "3, its power as it last existed");
}

/// Pyrotechnic Performer ignores an opponent's creature turned face up.
#[test]
fn pyrotechnic_performer_ignores_the_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PYROTECHNIC_PERFORMER])
        .hand(P1, &[BOLRAC_CLAN_BASHER])
        .mana(P1, ManaType::Red, 8)
        .build();
    let card = s.find_in_hand(P1, &BOLRAC_CLAN_BASHER).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P1, card)
            .payment(disguise_payment())
            .build(),
    ));
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P1, id)
            .payment(disguise_payment())
            .build(),
    );
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Goblin Maskmaker: "Whenever this creature attacks, face-down spells you
/// cast this turn cost {1} less to cast." The reduction covers a spell cast
/// after combat, and not before the attack.
#[test]
fn goblin_maskmaker_makes_face_down_spells_cheaper_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_MASKMAKER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DEFENESTRATED_PHANTOM])
        .build();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let maskmaker = s.find_on_battlefield(P0, &GOBLIN_MASKMAKER).unwrap();
    let phantom = s.find_in_hand(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let face_down_with = |lands: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::tap(lands)
    };
    assert!(
        cast_from(&s, P0, phantom, vec![], face_down_with(&lands[..2])).is_err(),
        "{{3}} before the attack"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[maskmaker], P1);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let phantom = s.find_in_hand(P0, &DEFENESTRATED_PHANTOM).unwrap();
    let s = resolve_top(&cast_from(&s, P0, phantom, vec![], face_down_with(&lands[..2])).unwrap());
    let down = *s.battlefield.last().unwrap();
    assert!(
        s.object(down).unwrap().face_down,
        "cast face down for {{2}}"
    );
}

/// A face-up spell isn't reduced by Goblin Maskmaker.
#[test]
fn goblin_maskmaker_doesnt_reduce_face_up_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_MASKMAKER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[INNOCENT_BYSTANDER])
        .build();
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let maskmaker = s.find_on_battlefield(P0, &GOBLIN_MASKMAKER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[maskmaker], P1);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    // Innocent Bystander costs {1}{R}: one Mountain would pay it if the
    // reduction (face-down spells only) applied.
    assert!(
        try_cast(
            &s,
            P0,
            &INNOCENT_BYSTANDER,
            vec![],
            Payment::tap(&lands[..1])
        )
        .is_err(),
        "a face-up spell costs full price"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &INNOCENT_BYSTANDER,
            vec![],
            Payment::tap(&lands[..2])
        )
        .is_ok()
    );
}

/// Person of Interest: "When this creature enters, suspect it. Create a 2/2
/// white and blue Detective creature token." Only the creature is suspected.
#[test]
fn person_of_interest_suspects_itself_and_makes_a_detective() {
    let s = Scenario::new()
        .hand(P0, &[PERSON_OF_INTEREST])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PERSON_OF_INTEREST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let person = s.find_on_battlefield(P0, &PERSON_OF_INTEREST).unwrap();
    assert!(s.object(person).unwrap().suspected);
    assert!(s.has_keyword(person, Keyword::Menace));
    let detective = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Detective Token")
        .expect("a Detective token");
    assert!(!detective.suspected);
    assert_eq!(
        (s.power(detective.id), s.toughness(detective.id)),
        (Some(2), Some(2))
    );
}

/// Rubblebelt Braggart: "Whenever this creature attacks, if it's not
/// suspected, you may suspect it." Both answers; and already suspected, it
/// doesn't trigger.
#[test]
fn rubblebelt_braggart_may_suspect_itself_when_it_attacks() {
    let attack_with_braggart = |suspect_first: bool, answer: Option<usize>| {
        let mut sc = Scenario::new().battlefield(P0, &[RUBBLEBELT_BRAGGART]);
        if suspect_first {
            sc = sc.card_in_hand(P0, suspect_spell("suspect-it", true));
        }
        let s = sc.build();
        let braggart = s.find_on_battlefield(P0, &RUBBLEBELT_BRAGGART).unwrap();
        let s = if suspect_first {
            let spell = s.find_in_hand_named(P0, "suspect-it").unwrap();
            resolve_top(
                &cast_from(
                    &s,
                    P0,
                    spell,
                    vec![Target::Object(braggart)],
                    Payment::from_pool(),
                )
                .unwrap(),
            )
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[braggart], P1);
        match answer {
            Some(o) => {
                assert_eq!(s.stack.len(), 1);
                option(&resolve_top(&s), P0, o)
            }
            None => {
                assert!(s.stack.is_empty(), "no trigger when it's already suspected");
                s
            }
        }
        .object(braggart)
        .unwrap()
        .suspected
    };
    assert!(attack_with_braggart(false, Some(1)));
    assert!(!attack_with_braggart(false, Some(0)));
    assert!(attack_with_braggart(true, None));
}

/// Innocent Bystander: "Whenever this creature is dealt 3 or more damage,
/// investigate." Two damage doesn't, three does (it dies either way).
#[test]
fn innocent_bystander_investigates_when_dealt_three_or_more() {
    let run = |burn: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[INNOCENT_BYSTANDER])
            .hand(P0, std::slice::from_ref(burn))
            .mana(P0, ManaType::Red, 1)
            .build();
        let bystander = s.find_on_battlefield(P0, &INNOCENT_BYSTANDER).unwrap();
        let mut s = cast(
            &s,
            P0,
            burn,
            vec![Target::Object(bystander)],
            Payment::from_pool(),
        );
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert!(s.find_on_battlefield(P0, &INNOCENT_BYSTANDER).is_none());
        clues(&s, P0)
    };
    assert_eq!(run(&SHOCK), 0, "2 damage");
    assert_eq!(run(&LIGHTNING_BOLT), 1, "3 damage");
}

/// Vengeful Tracker killed in response still deals its 2 damage, as it last
/// existed (rules 113.7a, 608.2h).
#[test]
fn vengeful_tracker_deals_its_damage_after_leaving_the_battlefield() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VENGEFUL_TRACKER])
        .battlefield(P1, &[KNIFE])
        .hand(P1, &[SHOCK])
        .library(P1, &[FOREST, FOREST])
        .mana(P1, ManaType::Red, 3)
        .build();
    let knife = s.find_on_battlefield(P1, &KNIFE).unwrap();
    let tracker = s.find_on_battlefield(P0, &VENGEFUL_TRACKER).unwrap();
    let i = ability_index(&s, knife, "Sacrifice this Equipment");
    let s = activate(&s, P1, knife, i, vec![], Payment::from_pool()).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(tracker)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &VENGEFUL_TRACKER).is_none());
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).life,
        18,
        "dealt by the Tracker as it last existed"
    );
}

/// Vengeful Tracker: "Whenever an opponent sacrifices an artifact, this
/// creature deals 2 damage to them." Not when you sacrifice one.
#[test]
fn vengeful_tracker_hurts_opponents_who_sacrifice_artifacts() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VENGEFUL_TRACKER])
        .battlefield(P1, &[KNIFE])
        .library(P1, &[FOREST, FOREST])
        .mana(P1, ManaType::Red, 2)
        .build();
    let knife = s.find_on_battlefield(P1, &KNIFE).unwrap();
    let i = ability_index(&s, knife, "Sacrifice this Equipment");
    let s = activate(&s, P1, knife, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).life,
        18,
        "2 damage to the sacrificing opponent"
    );
    assert_eq!(s.player(P0).life, 20);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 1, "the draw resolved too");

    let s = Scenario::new()
        .battlefield(P0, &[VENGEFUL_TRACKER, KNIFE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let knife = s.find_on_battlefield(P0, &KNIFE).unwrap();
    let i = ability_index(&s, knife, "Sacrifice this Equipment");
    let s = activate(&s, P0, knife, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "only the draw ability");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Frantic Scapegoat: "Haste. When this creature enters, suspect it.
/// Whenever one or more other creatures you control enter, if this creature
/// is suspected, you may suspect one of the other creatures. If you do,
/// this creature is no longer suspected."
#[test]
fn frantic_scapegoat_passes_the_suspicion_to_a_new_creature() {
    let s = Scenario::new()
        .hand(P0, &[FRANTIC_SCAPEGOAT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRANTIC_SCAPEGOAT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let goat = s.find_on_battlefield(P0, &FRANTIC_SCAPEGOAT).unwrap();
    assert!(s.object(goat).unwrap().suspected, "it suspects itself");
    assert!(s.has_keyword(goat, Keyword::Haste));

    // Declined: nothing changes.
    let s2 = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s2 = option(&resolve_top(&s2), P0, 0);
    assert!(s2.object(goat).unwrap().suspected);

    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = option(&resolve_top(&s), P0, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().suspected);
    assert!(!s.object(goat).unwrap().suspected, "no longer suspected");
}

/// Frantic Scapegoat: "If you do, this creature is no longer suspected":
/// with the entered creature gone before the trigger resolves, nothing is
/// suspected, so it stays suspected.
#[test]
fn frantic_scapegoat_stays_suspected_when_nothing_is_suspected_instead() {
    let s = Scenario::new()
        .hand(P0, &[FRANTIC_SCAPEGOAT, GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRANTIC_SCAPEGOAT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let goat = s.find_on_battlefield(P0, &FRANTIC_SCAPEGOAT).unwrap();
    assert!(s.object(goat).unwrap().suspected);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.object(goat).unwrap().suspected, "still suspected");
}

/// Frantic Scapegoat's trigger needs it to be suspected: with it unsuspected
/// a creature entering does nothing.
#[test]
fn frantic_scapegoat_ignores_creatures_when_it_isnt_suspected() {
    let s = Scenario::new()
        .battlefield(P0, &[FRANTIC_SCAPEGOAT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        s.stack.is_empty(),
        "the Scapegoat isn't suspected: no trigger"
    );
    assert!(s.pending.is_none());
}

/// Cornered Crook: "When this creature enters, you may sacrifice an
/// artifact. When you do, this creature deals 3 damage to any target."
#[test]
fn cornered_crook_may_sacrifice_an_artifact_to_deal_three_damage() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[MIND_STONE])
            .hand(P0, &[CORNERED_CROOK])
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let enter = |s: &GameState| {
        // The creature spell, then its enters trigger.
        resolve_top(&resolve_top(&cast(
            s,
            P0,
            &CORNERED_CROOK,
            vec![],
            Payment::from_pool(),
        )))
    };
    // Sacrifice your own artifact (not the opponent's); 3 damage to a player.
    let s = enter(&build());
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &MIND_STONE).is_some());
    assert_eq!(s.player(P1).life, 17);

    // Declined: nothing happens.
    let s = choose(&enter(&build()), P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Cornered Crook with no artifact to sacrifice has nothing to pay.
#[test]
fn cornered_crook_without_an_artifact_does_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[CORNERED_CROOK])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CORNERED_CROOK,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Crime Novelist: "Whenever you sacrifice an artifact, put a +1/+1 counter
/// on this creature and add {R}." Not when an opponent sacrifices one.
#[test]
fn crime_novelist_grows_and_adds_red_when_you_sacrifice_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[CRIME_NOVELIST, KNIFE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let novelist = s.find_on_battlefield(P0, &CRIME_NOVELIST).unwrap();
    let knife = s.find_on_battlefield(P0, &KNIFE).unwrap();
    let i = ability_index(&s, knife, "Sacrifice this Equipment");
    let s = activate(&s, P0, knife, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the draw and the Novelist's trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(novelist), Some(2));
    assert_eq!(s.toughness(novelist), Some(4));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CRIME_NOVELIST])
        .battlefield(P1, &[KNIFE])
        .library(P1, &[FOREST, FOREST])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let novelist = s.find_on_battlefield(P0, &CRIME_NOVELIST).unwrap();
    let knife = s.find_on_battlefield(P1, &KNIFE).unwrap();
    let i = ability_index(&s, knife, "Sacrifice this Equipment");
    let s = activate(&s, P1, knife, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "only the draw");
    assert_eq!(s.power(novelist), Some(1));
}

/// Reckless Detective: "Whenever this creature attacks, you may sacrifice an
/// artifact or discard a card. If you do, draw a card and this creature gets
/// +2/+0 until end of turn." Each way to pay, and declining.
#[test]
fn reckless_detective_loots_for_power_when_it_attacks() {
    let run = |pay: &str| {
        let s = Scenario::new()
            .battlefield(P0, &[RECKLESS_DETECTIVE, SOL_RING])
            .hand(P0, &[FOREST])
            .library(P0, &[ISLAND, ISLAND])
            .build();
        let detective = s.find_on_battlefield(P0, &RECKLESS_DETECTIVE).unwrap();
        let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[detective], P1);
        let s = resolve_top(&s);
        let s = match pay {
            "sacrifice" => choose(&s, P0, vec![ring]),
            "discard" => choose(&s, P0, vec![forest]),
            _ => choose(&s, P0, vec![]),
        };
        (s, detective)
    };
    let (s, detective) = run("sacrifice");
    assert_eq!(s.power(detective), Some(2));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert_eq!(s.player(P0).hand.len(), 2, "kept the Forest, drew a card");
    let (s, detective) = run("discard");
    assert_eq!(s.power(detective), Some(2));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "discarded, drew a card");
    let (s, detective) = run("decline");
    assert_eq!(s.power(detective), Some(0));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Gearbane Orangutan, first mode: "Destroy up to one target artifact."
#[test]
fn gearbane_orangutan_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[GEARBANE_ORANGUTAN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GEARBANE_ORANGUTAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Gearbane Orangutan, second mode: "Sacrifice an artifact. If you do, put
/// two +1/+1 counters on this creature." Without an artifact, no counters.
#[test]
fn gearbane_orangutan_sacrifices_an_artifact_for_counters() {
    let run = |with_artifact: bool| {
        let mut sc = Scenario::new()
            .battlefield(P1, &[MIND_STONE])
            .hand(P0, &[GEARBANE_ORANGUTAN])
            .mana(P0, ManaType::Red, 3);
        if with_artifact {
            sc = sc.battlefield(P0, &[SOL_RING]);
        }
        let s = resolve_top(&cast(
            &sc.build(),
            P0,
            &GEARBANE_ORANGUTAN,
            vec![],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, 1);
        let s = resolve_top(&s);
        let ape = s.find_on_battlefield(P0, &GEARBANE_ORANGUTAN).unwrap();
        assert!(
            s.find_on_battlefield(P1, &MIND_STONE).is_some(),
            "yours only"
        );
        (s.power(ape), s.find_on_battlefield(P0, &SOL_RING).is_some())
    };
    assert_eq!(run(true), (Some(4), false));
    assert_eq!(run(false), (Some(2), false));
}

/// Harried Dronesmith: "At the beginning of combat on your turn, create a
/// 1/1 colorless Thopter artifact creature token with flying. It gains haste
/// until end of turn. Sacrifice it at the beginning of your next end step."
#[test]
fn harried_dronesmith_makes_a_hasty_thopter_that_is_sacrificed_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[HARRIED_DRONESMITH])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let thopter = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Thopter Token")
        .expect("a Thopter")
        .id;
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(1), Some(1)));
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert!(s.has_keyword(thopter, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(
        s.permanents().all(|o| o.card.name != "Thopter Token"),
        "sacrificed at the end step"
    );
}

/// Harried Dronesmith's trigger is only on your own turn.
#[test]
fn harried_dronesmith_ignores_the_opponents_combat() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HARRIED_DRONESMITH])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
}

/// Krenko's Buzzcrusher: "When this creature enters, for each player,
/// destroy up to one nonbasic land that player controls. For each land
/// destroyed this way, its controller may search their library for a basic
/// land card, put it onto the battlefield tapped, then shuffle."
#[test]
fn krenkos_buzzcrusher_destroys_a_nonbasic_land_per_player_and_they_fetch() {
    let s = Scenario::new()
        .battlefield(P0, &[HALLOWED_FOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[EVOLVING_WILDS, MOUNTAIN])
        .hand(P0, &[KRENKOS_BUZZCRUSHER])
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let fountain = s.find_on_battlefield(P0, &HALLOWED_FOUNTAIN).unwrap();
    let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id == Some(MOUNTAIN))
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KRENKOS_BUZZCRUSHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // A basic land can't be chosen: only the nonbasic one is a candidate.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![mountains[0]],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![fountain]);
    let s = choose(&s, P0, vec![wilds]);
    assert!(s.find_on_battlefield(P0, &HALLOWED_FOUNTAIN).is_none());
    assert!(s.find_on_battlefield(P1, &EVOLVING_WILDS).is_none());
    assert_eq!(s.find_all_on_battlefield(P0, &MOUNTAIN).len(), 1);
    assert_eq!(s.find_all_on_battlefield(P1, &MOUNTAIN).len(), 1);
    // Each land's controller searches: P0 first, then P1.
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    // Rules 101.4, 608.2e: it enters once P1 has searched too.
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    let s = option(&s, P1, 1);
    let plains = find_in_library(&s, P1, &PLAINS).unwrap();
    let s = choose(&s, P1, vec![plains]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.object(plains).unwrap().tapped);
    assert!(s.pending.is_none());
}

/// Krenko's Buzzcrusher: "up to one" per player, and a player whose land
/// wasn't destroyed doesn't search; whoever's land was destroyed may decline.
#[test]
fn krenkos_buzzcrusher_only_the_destroyed_lands_controllers_may_search() {
    let s = Scenario::new()
        .battlefield(P0, &[HALLOWED_FOUNTAIN])
        .battlefield(P1, &[EVOLVING_WILDS])
        .hand(P0, &[KRENKOS_BUZZCRUSHER])
        .library(P0, &[FOREST])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KRENKOS_BUZZCRUSHER,
        vec![],
        Payment::from_pool(),
    )));
    // Spare your own land; destroy the opponent's.
    let s = choose(&s, P0, vec![]);
    let s = choose(&s, P0, vec![wilds]);
    assert!(s.find_on_battlefield(P0, &HALLOWED_FOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P1, &EVOLVING_WILDS).is_none());
    // Only P1 may search, and P1 declines.
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("expected P1's choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P1);
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &PLAINS).is_none());
}

/// Krenko, Baron of Tin Street: "{T}, Sacrifice an artifact: Put a +1/+1
/// counter on each Goblin you control." Goblins you control only, any
/// permanent type of creature; the artifact sacrificed as a cost triggers
/// the second ability too.
#[test]
fn krenko_baron_of_tin_street_grows_your_goblins() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KRENKO_BARON_OF_TIN_STREET,
                INNOCENT_BYSTANDER,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[INNOCENT_BYSTANDER])
        .build();
    let krenko = s
        .find_on_battlefield(P0, &KRENKO_BARON_OF_TIN_STREET)
        .unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bystander = s.find_on_battlefield(P0, &INNOCENT_BYSTANDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &INNOCENT_BYSTANDER).unwrap();
    let i = ability_index(&s, krenko, "Sacrifice an artifact");
    let s = activate(
        &s,
        P0,
        krenko,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(ring)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.object(krenko).unwrap().tapped);
    assert_eq!(s.stack.len(), 2, "the ability and the graveyard trigger");
    // Decline to pay {R} for the trigger, then the counters.
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = resolve_top(&s);
    assert_eq!(s.power(krenko), Some(4));
    assert_eq!(s.power(bystander), Some(3));
    assert_eq!(s.power(bears), Some(2), "not a Goblin");
    assert_eq!(s.power(theirs), Some(2), "not yours");
}

/// Krenko, Baron of Tin Street: "Whenever an artifact is put into a
/// graveyard from the battlefield, you may pay {R}. If you do, create a 1/1
/// red Goblin creature token. It gains haste until end of turn." Any
/// player's artifact; declining makes nothing.
#[test]
fn krenko_baron_of_tin_street_makes_goblins_when_artifacts_die() {
    let run = |pay_red: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[KRENKO_BARON_OF_TIN_STREET])
            .battlefield(P1, &[KNIFE])
            .library(P1, &[FOREST, FOREST])
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 2)
            .build();
        let knife = s.find_on_battlefield(P1, &KNIFE).unwrap();
        let i = ability_index(&s, knife, "Sacrifice this Equipment");
        let s = activate(&s, P1, knife, i, vec![], Payment::from_pool()).unwrap();
        // Krenko's trigger is above the draw ability.
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if pay_red {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = resolve_top(&s);
        s.permanents()
            .find(|o| o.card.name == "Goblin Token" && o.controller == P0)
            .map(|o| (s.power(o.id), s.has_keyword(o.id, Keyword::Haste)))
    };
    assert_eq!(run(true), Some((Some(1), true)));
    assert_eq!(run(false), None);
}

/// Concealed Weapon: "Equipped creature gets +3/+0. Equip {1}{R}". Cast face
/// up it's just an Equipment.
#[test]
fn concealed_weapon_equips_for_plus_three_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CONCEALED_WEAPON])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONCEALED_WEAPON,
        vec![],
        Payment::from_pool(),
    ));
    let weapon = s.find_on_battlefield(P0, &CONCEALED_WEAPON).unwrap();
    assert!(!s.characteristics(weapon).unwrap().is_creature());
    let i = s
        .abilities_of(weapon)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weapon,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(5));
}

/// Concealed Weapon: "Disguise {2}{R}. When this Equipment is turned face up,
/// attach it to target creature you control." Face down it's a 2/2 creature;
/// turned face up it attaches to the creature you choose (not an opponent's).
#[test]
fn concealed_weapon_attaches_when_turned_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CONCEALED_WEAPON])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &CONCEALED_WEAPON).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(disguise_payment())
            .build(),
    ));
    let weapon = *s.battlefield.last().unwrap();
    assert!(s.object(weapon).unwrap().face_down);
    assert_eq!((s.power(weapon), s.toughness(weapon)), (Some(2), Some(2)));
    let s = act(
        &s,
        GameAction::turn_face_up(P0, weapon)
            .payment(disguise_payment())
            .build(),
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(5), "attached: +3/+0");
    assert_eq!(s.power(giant), Some(3));
}

/// Convenient Target: "Enchant creature. When this Aura enters, suspect
/// enchanted creature. Enchanted creature gets +1/+1." It can enchant any
/// creature.
#[test]
fn convenient_target_suspects_and_pumps_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CONVENIENT_TARGET])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONVENIENT_TARGET,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().suspected);
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Convenient Target: "{2}{R}: Return this card from your graveyard to your
/// hand." Only from the graveyard, and with the mana.
#[test]
fn convenient_target_returns_from_the_graveyard_for_three_mana() {
    let s = Scenario::new()
        .graveyard(P0, &[CONVENIENT_TARGET])
        .mana(P0, ManaType::Red, 3)
        .build();
    let aura = s.find_in_graveyard(P0, &CONVENIENT_TARGET).unwrap();
    let i = ability_index(&s, aura, "Return this card");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &CONVENIENT_TARGET).is_some());
    assert!(s.find_in_graveyard(P0, &CONVENIENT_TARGET).is_none());

    let s = Scenario::new()
        .graveyard(P0, &[CONVENIENT_TARGET])
        .mana(P0, ManaType::Red, 2)
        .build();
    let aura = s.find_in_graveyard(P0, &CONVENIENT_TARGET).unwrap();
    let i = ability_index(&s, aura, "Return this card");
    assert!(activate(&s, P0, aura, i, vec![], Payment::from_pool()).is_err());
}

/// Expedited Inheritance: "Whenever a creature is dealt damage, its
/// controller may exile that many cards from the top of their library. They
/// may play those cards until the end of their next turn." The creature's
/// controller decides, for any creature, and may decline.
#[test]
fn expedited_inheritance_exiles_cards_for_the_damaged_creatures_controller() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[EXPEDITED_INHERITANCE])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P1, &[FOREST, ISLAND, MOUNTAIN, PLAINS])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = setup();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "it died");
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P1, "its controller chooses");
    // Declined.
    let declined = option(&s, P1, 0);
    assert!(declined.exile.is_empty());
    // Accepted: three cards, playable by P1 until the end of their next turn.
    let s = option(&s, P1, 1);
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.play_permissions.len(), 3);
    assert!(s.play_permissions.iter().all(|p| p.player == P1
        && p.until == PlayUntil::EndOfYourNextTurn
        && s.exile.contains(&p.card)));
}

/// Expedited Inheritance also works for your own creatures, and a creature
/// dealt damage that survives still triggers it (the amount is the damage).
#[test]
fn expedited_inheritance_triggers_for_your_own_surviving_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPEDITED_INHERITANCE, HILL_GIANT])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.exile.len(), 2, "2 damage: two cards");
    assert!(s.play_permissions.iter().all(|p| p.player == P0));
}

/// Knife: "During your turn, equipped creature gets +1/+0 and has first
/// strike." Only during your turn. It's also a Clue (a Clue Equipment).
#[test]
fn knife_equips_a_creature_during_your_turn_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, KNIFE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knife = s.find_on_battlefield(P0, &KNIFE).unwrap();
    assert!(s.characteristics(knife).unwrap().has_subtype("Clue"));
    assert!(s.characteristics(knife).unwrap().has_subtype("Equipment"));
    let i = s
        .abilities_of(knife)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            knife,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));

    // The opponent's turn: no bonus.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &KNIFE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
}

/// Knife: "{2}, Sacrifice this Equipment: Draw a card."
#[test]
fn knife_sacrifices_itself_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIFE])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let knife = s.find_on_battlefield(P0, &KNIFE).unwrap();
    let i = ability_index(&s, knife, "Sacrifice this Equipment");
    let s = resolve_top(&activate(&s, P0, knife, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &KNIFE).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Red Herring: "Haste. This creature attacks each combat if able. {2},
/// Sacrifice this creature: Draw a card." An artifact creature, a Clue Fish.
#[test]
fn red_herring_must_attack_and_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[RED_HERRING])
        .library(P0, &[FOREST, FOREST])
        .build();
    let herring = s.find_on_battlefield(P0, &RED_HERRING).unwrap();
    let c = s.characteristics(herring).unwrap();
    assert!(c.is_creature());
    assert!(c.has_subtype("Clue") && c.has_subtype("Fish"));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "it attacks each combat if able"
    );
    let s = attack(&s, P0, &[herring], P1);
    assert!(s.object(herring).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[RED_HERRING])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let herring = s.find_on_battlefield(P0, &RED_HERRING).unwrap();
    let i = ability_index(&s, herring, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, herring, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &RED_HERRING).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "For each land destroyed this way" (rule 701.8a): one Rest in Peace
/// exiled instead was still destroyed.
#[test]
fn krenkos_buzzcrusher_counts_a_land_exiled_as_it_was_destroyed() {
    let s = Scenario::new()
        .battlefield(P0, &[REST_IN_PEACE])
        .battlefield(P1, &[EVOLVING_WILDS])
        .hand(P0, &[KRENKOS_BUZZCRUSHER])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let wilds = bf(&s, P1, &EVOLVING_WILDS);
    let s = resolve_top(&play(&s, P0, &KRENKOS_BUZZCRUSHER, vec![]));
    let s = choose(&s, P0, vec![wilds]);
    let s = option(&s, P1, 1);
    let plains = find_in_library(&s, P1, &PLAINS).unwrap();
    let s = choose(&s, P1, vec![plains]);
    assert!(s.object(bf(&s, P1, &PLAINS)).unwrap().tapped);
}
