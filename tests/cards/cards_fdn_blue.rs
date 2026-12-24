//! Behaviour tests for the blue Foundations (FDN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn kicked_from_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

/// Answers a pending "discard N" choice with the given cards.
fn discard(s: &GameState, cards: Vec<ObjectId>) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Discard { .. },
                ..
            })
        ),
        "expected a discard choice, got {:?}",
        s.pending
    );
    choose(s, P0, cards)
}

#[test]
fn an_offer_you_cant_refuse_counters_a_noncreature_spell_and_its_controller_gets_two_treasures() {
    let s = Scenario::new()
        .hand(P0, &[OPT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .hand(P1, &[AN_OFFER_YOU_CANT_REFUSE])
        .mana(P1, ManaType::Blue, 1)
        .library(P0, &[FOREST; 3])
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &AN_OFFER_YOU_CANT_REFUSE,
        vec![Target::Object(opt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 0, "Opt was countered");
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.player(P0).library.len(), 3, "Opt never resolved");
    let treasures: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Treasure Token")
        .collect();
    assert_eq!(treasures.len(), 2);
    assert!(
        treasures.iter().all(|t| t.controller == P0),
        "the countered spell's controller creates them"
    );

    // A creature spell can't be targeted.
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, AN_OFFER_YOU_CANT_REFUSE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &AN_OFFER_YOU_CANT_REFUSE,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn chart_a_course_draws_two_then_discards_unless_you_attacked() {
    let base = Scenario::new()
        .hand(P0, &[CHART_A_COURSE, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .library(P0, &[FOREST, ISLAND, SWAMP]);
    let s = resolve_top(&cast(
        &base.clone().build(),
        P0,
        &CHART_A_COURSE,
        vec![],
        Payment::from_pool(),
    ));
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = discard(&s, vec![plains]);
    assert_eq!(s.player(P0).hand.len(), 2, "drew two, discarded one");
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());

    let s = resolve_top(&cast(
        &base.attacked_this_turn(true).build(),
        P0,
        &CHART_A_COURSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "raid: no discard");
    assert_eq!(s.player(P0).hand.len(), 3);
}

#[test]
fn dive_down_gives_plus_zero_plus_three_and_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DIVE_DOWN])
        .mana(P0, ManaType::Blue, 1)
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVE_DOWN,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.toughness(bear), Some(5));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    // The opponent can no longer target it.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &UNSUMMON,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Dive Down can only target a creature you control.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DIVE_DOWN])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DIVE_DOWN,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn essence_scatter_counters_only_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, OPT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .hand(P1, &[ESSENCE_SCATTER])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &ESSENCE_SCATTER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());

    let s = Scenario::new()
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .hand(P1, &[ESSENCE_SCATTER])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &ESSENCE_SCATTER,
            vec![Target::Object(opt)],
            Payment::from_pool()
        )
        .is_err(),
        "Opt isn't a creature spell"
    );
}

#[test]
fn finale_of_revelation_draws_x_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_REVELATION])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST; 5])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FINALE_OF_REVELATION,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.exile.len(), 1, "exiles itself");
    assert_eq!(s.max_hand_size(P0), Some(7));
}

#[test]
fn finale_of_revelation_with_x_ten_or_more_does_everything_else_instead() {
    let s = Scenario::new()
        .hand(P0, &[FINALE_OF_REVELATION])
        .battlefield_tapped(P0, &[ISLAND; 6])
        .mana(P0, ManaType::Blue, 12)
        .library(P0, &[FOREST; 5])
        .graveyard(P0, &[PLAINS; 6])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FINALE_OF_REVELATION,
        vec![],
        10,
        Payment::from_pool(),
    ));
    // Untap up to five lands.
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Untap { max: 5, .. },
            ..
        }) => choose(&s, P0, islands[..5].to_vec()),
        _ => s,
    };
    assert_eq!(s.player(P0).hand.len(), 10, "the graveyard was shuffled in");
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.exile.len(), 1, "exiles itself");
    let untapped = islands
        .iter()
        .filter(|i| !s.object(**i).unwrap().tapped)
        .count();
    assert_eq!(untapped, 5);
    assert_eq!(
        s.max_hand_size(P0).unwrap_or(usize::MAX),
        usize::MAX,
        "no maximum hand size"
    );
}

#[test]
fn fleeting_distraction_gives_minus_one_minus_zero_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FLEETING_DISTRACTION])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLEETING_DISTRACTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(1));
    assert_eq!(s.toughness(bear), Some(2));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn inspiration_from_beyond_mills_three_then_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[INSPIRATION_FROM_BEYOND])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[BEAR_CUB, OPT, FOREST, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSPIRATION_FROM_BEYOND,
        vec![],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 1, "only Opt; Inspiration is on the stack");
        }
        other => panic!("{other:?}"),
    }
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "milled three");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &INSPIRATION_FROM_BEYOND).is_some());

    // Flashback {5}{U}{U} from the graveyard; it's exiled afterwards.
    let s = Scenario::new()
        .graveyard(P0, &[INSPIRATION_FROM_BEYOND])
        .mana(P0, ManaType::Blue, 7)
        .library(P0, &[OPT, FOREST, ISLAND])
        .build();
    let card = s.find_in_graveyard(P0, &INSPIRATION_FROM_BEYOND).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_graveyard(P0, &INSPIRATION_FROM_BEYOND).is_none());
    exiled(&s, &INSPIRATION_FROM_BEYOND);
}

#[test]
fn into_the_roil_bounces_a_nonland_permanent_and_draws_if_kicked() {
    let base = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[INTO_THE_ROIL])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[ISLAND]);
    let s = base.clone().build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INTO_THE_ROIL,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "lands can't be targeted"
    );
    let unkicked = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_ROIL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(unkicked.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(unkicked.player(P0).hand.len(), 0, "no draw");

    let kicked = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_ROIL,
        vec![Target::Object(bear)],
        kicked_from_pool(),
    ));
    assert!(kicked.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(kicked.find_in_hand(P0, &ISLAND).is_some(), "kicked: draw");
}

#[test]
fn lunar_insight_draws_for_each_different_mana_value() {
    // Mana values: Bear Cub 2, Storm Fleet Spy 3, Corsair Captain 3,
    // Spectral Sailor 1; lands don't count. Three different values.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BEAR_CUB,
                STORM_FLEET_SPY,
                CORSAIR_CAPTAIN,
                SPECTRAL_SAILOR,
                ISLAND,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LUNAR_INSIGHT])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[FOREST; 5])
        .build();
    let s = resolve_top(&cast(&s, P0, &LUNAR_INSIGHT, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
}

#[test]
fn mystical_teachings_finds_an_instant_or_a_card_with_flash() {
    let s = Scenario::new()
        .hand(P0, &[MYSTICAL_TEACHINGS])
        .mana(P0, ManaType::Blue, 4)
        .library(
            P0,
            &[BEAR_CUB, OPT, SPECTRAL_SAILOR, CHART_A_COURSE, ISLAND],
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTICAL_TEACHINGS,
        vec![],
        Payment::from_pool(),
    ));
    let sailor = s.player(P0).library[2];
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 2, "Opt and Spectral Sailor");
            assert!(candidates.contains(&sailor));
        }
        other => panic!("{other:?}"),
    }
    let s = choose(&s, P0, vec![sailor]);
    assert!(s.find_in_hand(P0, &SPECTRAL_SAILOR).is_some());
    assert_eq!(s.player(P0).library.len(), 4);

    // Flashback {5}{B}.
    let s = Scenario::new()
        .graveyard(P0, &[MYSTICAL_TEACHINGS])
        .mana(P0, ManaType::Black, 6)
        .library(P0, &[OPT])
        .build();
    let card = s.find_in_graveyard(P0, &MYSTICAL_TEACHINGS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    let opt = s.player(P0).library[0];
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    exiled(&s, &MYSTICAL_TEACHINGS);
}

#[test]
fn unsummon_returns_target_creature_to_its_owners_hand() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.permanents().next().is_none());
}

/// Casts `card` from P0's hand with pool mana and resolves it, leaving any
/// enters trigger waiting for targets or on the stack.
fn cast_and_resolve(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

fn tokens_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

#[test]
fn arcanis_the_omnipotent_draws_three_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCANIS_THE_OMNIPOTENT])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST; 4])
        .build();
    let arcanis = s.find_on_battlefield(P0, &ARCANIS_THE_OMNIPOTENT).unwrap();
    let drawn = resolve_top(&activate(&s, P0, arcanis, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), 3);
    assert!(drawn.object(arcanis).unwrap().tapped);

    let bounced = resolve_top(&activate(&s, P0, arcanis, 1, vec![], Payment::from_pool()).unwrap());
    assert!(bounced.find_in_hand(P0, &ARCANIS_THE_OMNIPOTENT).is_some());
    assert!(bounced.permanents().next().is_none());
}

#[test]
fn bigfin_bouncer_and_exclusion_mage_bounce_an_opponents_creature() {
    for card in [BIGFIN_BOUNCER, EXCLUSION_MAGE] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Blue, 4)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = cast_and_resolve(&s, &card);
        assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(mine)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only a creature an opponent controls"
        );
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
        assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
        assert!(s.find_on_battlefield(P0, &card).is_some());
    }
    // P/T per the card data.
    let s = Scenario::new()
        .battlefield(P0, &[BIGFIN_BOUNCER, EXCLUSION_MAGE])
        .build();
    let bouncer = s.find_on_battlefield(P0, &BIGFIN_BOUNCER).unwrap();
    let mage = s.find_on_battlefield(P0, &EXCLUSION_MAGE).unwrap();
    assert_eq!((s.power(bouncer), s.toughness(bouncer)), (Some(3), Some(2)));
    assert_eq!((s.power(mage), s.toughness(mage)), (Some(2), Some(2)));
}

#[test]
fn brineborn_cutthroat_grows_when_you_cast_a_spell_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BRINEBORN_CUTTHROAT])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 2])
        .build();
    let cutthroat = s.find_on_battlefield(P0, &BRINEBORN_CUTTHROAT).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger is above Opt");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(cutthroat)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(cutthroat), Some(3));

    // On your own turn: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[BRINEBORN_CUTTHROAT])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 2])
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);

    // Flash: it can be cast on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[BRINEBORN_CUTTHROAT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRINEBORN_CUTTHROAT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BRINEBORN_CUTTHROAT).is_some());
}

#[test]
fn burrog_befuddler_flashes_in_and_shrinks_an_opponents_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BURROG_BEFUDDLER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast_and_resolve(&s, &BURROG_BEFUDDLER);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.power(angel), Some(3));
    assert_eq!(s.toughness(angel), Some(4));
}

#[test]
fn clinquant_skymage_gets_a_counter_for_each_card_you_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[CLINQUANT_SKYMAGE])
        .hand(P0, &[QUICK_STUDY])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[FOREST; 3])
        .build();
    let skymage = s.find_on_battlefield(P0, &CLINQUANT_SKYMAGE).unwrap();
    assert!(s.has_keyword(skymage, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 2, "one trigger per card drawn");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(skymage), Some(3));
    assert_eq!(s.toughness(skymage), Some(3));
}

#[test]
fn corsair_captain_makes_a_treasure_and_pumps_other_pirates() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_FLEET_SPY, BEAR_CUB])
        .hand(P0, &[CORSAIR_CAPTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let spy = s.find_on_battlefield(P0, &STORM_FLEET_SPY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_and_resolve(&s, &CORSAIR_CAPTAIN));
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 1);
    let captain = s.find_on_battlefield(P0, &CORSAIR_CAPTAIN).unwrap();
    assert_eq!(s.power(spy), Some(3), "other Pirates get +1/+1");
    assert_eq!(s.toughness(spy), Some(3));
    assert_eq!(s.power(bear), Some(2), "not a Pirate");
    assert_eq!(s.power(captain), Some(2), "\"other\"");
}

#[test]
fn eaten_by_piranhas_makes_a_vanilla_black_skeleton() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[EATEN_BY_PIRANHAS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Flash: cast on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EATEN_BY_PIRANHAS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(1));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
    let c = s.characteristics(angel).unwrap();
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(c.subtypes, vec!["Skeleton".to_string()]);
    assert!(c.types.contains(&CardType::Creature));
}

#[test]
fn harbinger_of_the_tides_has_flash_for_two_more_and_may_bounce_a_tapped_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[HARBINGER_OF_THE_TIDES])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let surcharge = Payment {
        additional: vec![AdditionalCost::FlashSurcharge],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &HARBINGER_OF_THE_TIDES,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "not at instant speed without paying the surcharge"
    );
    assert!(
        try_cast(&s, P0, &HARBINGER_OF_THE_TIDES, vec![], surcharge.clone()).is_err(),
        "{{U}}{{U}} can't pay {{2}}{{U}}{{U}}"
    );
    let s = Scenario::new().mana(P0, ManaType::Blue, 2).add_to(&s);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &HARBINGER_OF_THE_TIDES, vec![], surcharge));
    assert!(
        s.player(P0).mana_pool.is_empty(),
        "paid {{U}}{{U}} plus {{2}}"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the untapped Bear isn't a legal target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    let declined = option(&s, P0, 0);
    assert!(declined.object(angel).is_some());
    let bounced = option(&s, P0, 1);
    assert!(bounced.find_in_hand(P1, &SERRA_ANGEL).is_some());

    // At sorcery speed it costs just {U}{U}.
    let s = Scenario::new()
        .hand(P0, &[HARBINGER_OF_THE_TIDES])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARBINGER_OF_THE_TIDES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HARBINGER_OF_THE_TIDES).is_some());
}

#[test]
fn high_fae_trickster_lets_you_cast_spells_as_though_they_had_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HIGH_FAE_TRICKSTER])
        .hand(P0, &[BEAR_CUB, CHART_A_COURSE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .library(P0, &[FOREST; 2])
        .build();
    let trickster = s.find_on_battlefield(P0, &HIGH_FAE_TRICKSTER).unwrap();
    assert!(s.has_keyword(trickster, Keyword::Flying));
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = cast(&s, P0, &CHART_A_COURSE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);

    // Without it, a creature can't be cast on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[BEAR_CUB, HIGH_FAE_TRICKSTER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    // The Trickster itself has flash.
    let s = cast(&s, P0, &HIGH_FAE_TRICKSTER, vec![], Payment::from_pool());
    let _ = spell_at(&s, 0);
}

#[test]
fn second_card_drawn_each_turn_triggers_homunculus_horde_and_mischievous_mystic() {
    let s = Scenario::new()
        .battlefield(P0, &[HOMUNCULUS_HORDE, MISCHIEVOUS_MYSTIC])
        .hand(P0, &[OPT, QUICK_STUDY])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST; 5])
        .build();
    let mystic = s.find_on_battlefield(P0, &MISCHIEVOUS_MYSTIC).unwrap();
    assert!(s.has_keyword(mystic, Keyword::Flying));
    // Opt: scry 1, then the first draw — no trigger.
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.stack.is_empty(), "first draw: no trigger");
    // Quick Study: the second and third cards; only the second triggers.
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 2, "both trigger once");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.find_all_on_battlefield(P0, &HOMUNCULUS_HORDE).len(), 2);
    let copy = s
        .find_all_on_battlefield(P0, &HOMUNCULUS_HORDE)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("a token copy");
    assert_eq!(s.power(copy), Some(2));
    let faeries = tokens_named(&s, P0, "Faerie Token");
    assert_eq!(faeries.len(), 1);
    assert_eq!(s.power(faeries[0]), Some(1));
    assert!(s.has_keyword(faeries[0], Keyword::Flying));
}

#[test]
fn icewind_elemental_loots_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[ICEWIND_ELEMENTAL, PLAINS])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&cast_and_resolve(&s, &ICEWIND_ELEMENTAL));
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew first");
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    let elemental = s.find_on_battlefield(P0, &ICEWIND_ELEMENTAL).unwrap();
    assert!(s.has_keyword(elemental, Keyword::Flying));
}

#[test]
fn kitesail_corsair_flies_only_while_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KITESAIL_CORSAIR])
        .build();
    let corsair = s.find_on_battlefield(P0, &KITESAIL_CORSAIR).unwrap();
    assert!(!s.has_keyword(corsair, Keyword::Flying));
    let s = attack(&s, P0, &[corsair], P1);
    assert!(s.has_keyword(corsair, Keyword::Flying));
}

#[test]
fn kitesail_corsair_cant_be_blocked_by_a_ground_creature_when_attacking() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KITESAIL_CORSAIR])
            .battlefield(P1, &[BEAR_CUB]),
    );
    let corsair = g.bf(P0, &KITESAIL_CORSAIR);
    let bear = g.bf(P1, &BEAR_CUB);
    g.attack(P0, &[corsair], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.rejected(
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bear,
                attacker: corsair,
            }],
        )
        .build(),
    );
}

#[test]
fn lightshell_duo_surveils_two_on_entering_and_has_prowess() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTSHELL_DUO])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let forest = s.player(P0).library[0];
    let s = resolve_top(&cast_and_resolve(&s, &LIGHTSHELL_DUO));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { looked },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("{other:?}"),
    }
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);

    let duo = s.find_on_battlefield(P0, &LIGHTSHELL_DUO).unwrap();
    let s = Scenario::new()
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .add_to(&s);
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.power(duo), Some(4), "prowess");
    assert_eq!(s.toughness(duo), Some(5));
}

#[test]
fn skyship_buccaneer_draws_on_entering_only_with_raid() {
    let base = Scenario::new()
        .hand(P0, &[SKYSHIP_BUCCANEER])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[FOREST]);
    let s = cast_and_resolve(&base.clone().build(), &SKYSHIP_BUCCANEER);
    assert!(s.stack.is_empty(), "no raid: no trigger");
    assert!(s.player(P0).hand.is_empty());
    let buccaneer = s.find_on_battlefield(P0, &SKYSHIP_BUCCANEER).unwrap();
    assert!(s.has_keyword(buccaneer, Keyword::Flying));

    let s = resolve_top(&cast_and_resolve(
        &base.attacked_this_turn(true).build(),
        &SKYSHIP_BUCCANEER,
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn spectral_sailor_flashes_in_and_draws_for_four() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SPECTRAL_SAILOR])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[FOREST])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTRAL_SAILOR,
        vec![],
        Payment::from_pool(),
    ));
    let sailor = s.find_on_battlefield(P0, &SPECTRAL_SAILOR).unwrap();
    assert!(s.has_keyword(sailor, Keyword::Flying));
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&activate(&s, P0, sailor, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn sphinx_of_the_final_word_cant_be_countered_and_protects_your_spells() {
    // The Sphinx itself can't be countered.
    let s = Scenario::new()
        .hand(P0, &[SPHINX_OF_THE_FINAL_WORD, OPT])
        .mana(P0, ManaType::Blue, 7)
        .hand(P1, &[CANCEL])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &SPHINX_OF_THE_FINAL_WORD,
        vec![],
        Payment::from_pool(),
    );
    let sphinx = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(sphinx)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let sphinx = s
        .find_on_battlefield(P0, &SPHINX_OF_THE_FINAL_WORD)
        .expect("resolved despite Cancel");
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    assert!(s.has_keyword(sphinx, Keyword::Hexproof));

    // Your instants and sorceries can't be countered while it's out.
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_THE_FINAL_WORD])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 2])
        .hand(P1, &[CANCEL, UNSUMMON])
        .mana(P1, ManaType::Blue, 4)
        .build();
    let sphinx = s
        .find_on_battlefield(P0, &SPHINX_OF_THE_FINAL_WORD)
        .unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &UNSUMMON,
            vec![Target::Object(sphinx)],
            Payment::from_pool()
        )
        .is_err(),
        "hexproof"
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(opt)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "Opt is still on the stack");
    assert!(s.find_in_graveyard(P0, &OPT).is_none());
}

#[test]
fn starlight_snare_taps_the_creature_and_keeps_it_tapped() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[STARLIGHT_SNARE])
            .mana(P0, ManaType::Blue, 3)
            .library(P0, &[FOREST; 3])
            .library(P1, &[FOREST; 3]),
    );
    let angel = g.bf(P1, &SERRA_ANGEL);
    g.cast(P0, &STARLIGHT_SNARE, vec![Target::Object(angel)]);
    g.resolve_top();
    g.resolve_top();
    assert!(g.s.object(angel).unwrap().tapped, "tapped on entering");
    g.advance_to(2, Step::Upkeep);
    assert!(
        g.s.object(angel).unwrap().tapped,
        "doesn't untap in its controller's untap step"
    );
}

#[test]
fn strix_lookout_loots_and_has_flying_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIX_LOOKOUT])
        .hand(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .library(P0, &[ISLAND])
        .build();
    let strix = s.find_on_battlefield(P0, &STRIX_LOOKOUT).unwrap();
    assert!(s.has_keyword(strix, Keyword::Flying));
    assert!(s.has_keyword(strix, Keyword::Vigilance));
    let s = resolve_top(&activate(&s, P0, strix, 2, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(strix).unwrap().tapped);
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
}

#[test]
fn tempest_djinn_gets_plus_one_for_each_basic_island() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPEST_DJINN, ISLAND, ISLAND, ISLAND, FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    let djinn = s.find_on_battlefield(P0, &TEMPEST_DJINN).unwrap();
    assert_eq!(s.power(djinn), Some(3));
    assert_eq!(s.toughness(djinn), Some(4));
    assert!(s.has_keyword(djinn, Keyword::Flying));
}

#[test]
fn voracious_greatshark_flashes_in_and_counters_an_artifact_or_creature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .hand(P0, &[VORACIOUS_GREATSHARK])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast_and_resolve(&s, &VORACIOUS_GREATSHARK);
    assert!(s.find_on_battlefield(P0, &VORACIOUS_GREATSHARK).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());

    // A noncreature, nonartifact spell isn't a legal target: the trigger
    // is removed for lack of targets (rule 603.3d).
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[OPT])
        .mana(P1, ManaType::Blue, 1)
        .library(P1, &[FOREST; 2])
        .hand(P0, &[VORACIOUS_GREATSHARK])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast_and_resolve(&s, &VORACIOUS_GREATSHARK);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "only Opt remains");
}

fn incubation() -> CounterKind {
    CounterKind::Named("incubation".into())
}

#[test]
fn drake_hatcher_gets_incubation_counters_from_combat_damage() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DRAKE_HATCHER]),
    );
    let hatcher = g.bf(P0, &DRAKE_HATCHER);
    g.attack(P0, &[hatcher], P1);
    assert!(!g.s.object(hatcher).unwrap().tapped, "vigilance");
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(g.life(P1), 19);
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top();
    assert_eq!(
        g.s.object(hatcher).unwrap().counter(&incubation()),
        1,
        "that many: one damage"
    );
}

#[test]
fn drake_hatcher_removes_three_incubation_counters_for_a_drake() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAKE_HATCHER])
        .counters(P0, &DRAKE_HATCHER, incubation(), 4)
        .build();
    let hatcher = s.find_on_battlefield(P0, &DRAKE_HATCHER).unwrap();
    let s = resolve_top(&activate(&s, P0, hatcher, 3, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(hatcher).unwrap().counter(&incubation()), 1);
    let drake = s.find_on_battlefield_named(P0, "Drake Token").unwrap();
    assert!(s.object(drake).unwrap().card.is_token);
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(2), Some(2)));
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert!(
        activate(&s, P0, hatcher, 3, vec![], Payment::from_pool()).is_err(),
        "only one counter left"
    );
}

#[test]
fn drake_hatcher_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAKE_HATCHER])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 2])
        .build();
    let hatcher = s.find_on_battlefield(P0, &DRAKE_HATCHER).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    assert_eq!((s.power(hatcher), s.toughness(hatcher)), (Some(2), Some(4)));
}

#[test]
fn gateway_sneak_is_unblockable_after_a_gate_enters_and_draws_on_damage() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[GATEWAY_SNEAK])
            .hand(P0, &[DIMIR_GUILDGATE])
            .battlefield(P1, &[AEGIS_TURTLE])
            .library(P0, &[FOREST; 2]),
    );
    let sneak = g.bf(P0, &GATEWAY_SNEAK);
    let turtle = g.bf(P1, &AEGIS_TURTLE);
    g.play_land(P0, &DIMIR_GUILDGATE);
    assert_eq!(g.s.stack.len(), 1, "a Gate you control entered");
    g.resolve_top();
    g.advance_to(1, Step::DeclareAttackers);
    g.attack(P0, &[sneak], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.rejected(
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: turtle,
                attacker: sneak,
            }],
        )
        .build(),
    );
    g.block(P1, &[]);
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(g.life(P1), 19);
    let hand = g.s.player(P0).hand.len();
    g.resolve_top();
    assert_eq!(g.s.player(P0).hand.len(), hand + 1, "drew a card");
}

#[test]
fn gateway_sneak_can_be_blocked_without_a_gate() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GATEWAY_SNEAK])
            .battlefield(P1, &[AEGIS_TURTLE]),
    );
    let sneak = g.bf(P0, &GATEWAY_SNEAK);
    let turtle = g.bf(P1, &AEGIS_TURTLE);
    g.attack(P0, &[sneak], P1);
    g.advance_to(1, Step::DeclareBlockers);
    g.block(P1, &[(turtle, sneak)]);
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(g.life(P1), 20);
    assert!(g.s.stack.is_empty(), "no combat damage to a player");
}

#[test]
fn kiora_the_rising_tide_draws_two_then_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[KIORA_THE_RISING_TIDE, PLAINS, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND, FOREST])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KIORA_THE_RISING_TIDE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 4, "drew two first");
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![plains, swamp]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn kiora_the_rising_tide_may_create_scion_of_the_deep_with_threshold() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KIORA_THE_RISING_TIDE])
        .graveyard(P0, &[FOREST; 7])
        .build();
    let kiora = s.find_on_battlefield(P0, &KIORA_THE_RISING_TIDE).unwrap();
    let s = attack(&s, P0, &[kiora], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    let declined = option(&s, P0, 0);
    assert!(
        declined
            .find_on_battlefield_named(P0, "Scion of the Deep")
            .is_none()
    );
    let s = option(&s, P0, 1);
    let scion = s
        .find_on_battlefield_named(P0, "Scion of the Deep")
        .unwrap();
    let c = s.characteristics(scion).unwrap();
    assert!(c.is_token);
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(c.subtypes, vec!["Octopus".to_string()]);
    assert_eq!((s.power(scion), s.toughness(scion)), (Some(8), Some(8)));

    // Six cards: no trigger.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KIORA_THE_RISING_TIDE])
        .graveyard(P0, &[FOREST; 6])
        .build();
    let kiora = s.find_on_battlefield(P0, &KIORA_THE_RISING_TIDE).unwrap();
    let s = attack(&s, P0, &[kiora], P1);
    assert!(s.stack.is_empty());
}

#[test]
fn sphinx_of_forgotten_lore_gives_an_instant_flashback_for_its_mana_cost() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPHINX_OF_FORGOTTEN_LORE])
        .graveyard(P0, &[UNSUMMON, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sphinx = s
        .find_on_battlefield(P0, &SPHINX_OF_FORGOTTEN_LORE)
        .unwrap();
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    let unsummon = s.find_in_graveyard(P0, &UNSUMMON).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[sphinx], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card isn't an instant or sorcery"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(unsummon)]));
    let s = cast_from(
        &s,
        P0,
        unsummon,
        vec![Target::Object(angel)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .expect("flashback for {U}");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    exiled(&s, &UNSUMMON);
}

#[test]
fn extravagant_replication_copies_another_nonland_permanent_each_upkeep() {
    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[EXTRAVAGANT_REPLICATION, SERRA_ANGEL, ISLAND])
            .library(P0, &[FOREST; 3])
            .library(P1, &[FOREST; 3]),
    );
    let replication = g.bf(P0, &EXTRAVAGANT_REPLICATION);
    let angel = g.bf(P0, &SERRA_ANGEL);
    let island = g.bf(P0, &ISLAND);
    g.advance_to(2, Step::Upkeep);
    assert!(matches!(
        g.s.pending,
        Some(Decision::TriggerTargets { player: P0, .. })
    ));
    for illegal in [replication, island] {
        g.rejected(GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(illegal)],
        });
    }
    g.act(GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(angel)],
    });
    g.resolve_top();
    let angels = g.s.find_all_on_battlefield(P0, &SERRA_ANGEL);
    assert_eq!(angels.len(), 2);
    let token = angels
        .into_iter()
        .find(|id| g.s.object(*id).unwrap().card.is_token)
        .expect("a token copy");
    assert_eq!((g.s.power(token), g.s.toughness(token)), (Some(4), Some(4)));
    assert!(g.s.has_keyword(token, Keyword::Flying));
}
