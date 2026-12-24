//! Streets of New Capenna, white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Paid with these sources, for the printed alternative cost (rule 118.9).
fn alternative(sources: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::tap(sources)
    }
}

/// Raffine's Guidance: the enchanted creature gets +1/+1; cast from the
/// graveyard by paying {2}{W} rather than its mana cost, and only that way.
#[test]
fn raffines_guidance_returns_from_the_graveyard_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[RAFFINES_GUIDANCE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_graveyard(P0, &RAFFINES_GUIDANCE).unwrap();
    // Not for its mana cost from the graveyard.
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::tap(&plains[..1])
        )
        .is_err()
    );
    // Not for {W} as the alternative cost: it's {2}{W}.
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            alternative(&plains[..1])
        )
        .is_err()
    );
    assert!(queries::can_cast(&s, card, false, None));
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(bear)],
        alternative(&plains),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

/// Raffine's Guidance: from the hand, only for its mana cost {W}.
#[test]
fn raffines_guidance_from_hand_costs_its_mana_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[RAFFINES_GUIDANCE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RAFFINES_GUIDANCE,
            vec![Target::Object(bear)],
            alternative(&plains),
        )
        .is_err(),
        "the {{2}}{{W}} cost is only for the graveyard"
    );
    let s = cast(
        &s,
        P0,
        &RAFFINES_GUIDANCE,
        vec![Target::Object(bear)],
        Payment::tap(&plains[..1]),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

/// Halo Fountain: untapping tapped creatures you control pays for a
/// Citizen (one) and a card (two).
#[test]
fn halo_fountain_untaps_creatures_to_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[HALO_FOUNTAIN, PLAINS, PLAINS])
        .battlefield_tapped(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[PLAINS; 2])
        .build();
    let fountain = s.find_on_battlefield(P0, &HALO_FOUNTAIN).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let untapping = |ids: Vec<ObjectId>, lands: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Untap(ids)],
        ..Payment::tap(lands)
    };

    let citizen = ability_index(&s, fountain, "Citizen creature token");
    let s1 = activate(
        &s,
        P0,
        fountain,
        citizen,
        vec![],
        untapping(vec![cub], &plains[..1]),
    )
    .unwrap();
    assert!(!s1.object(cub).unwrap().tapped);
    assert!(s1.object(fountain).unwrap().tapped);
    let s1 = resolve_top(&s1);
    let token = s1.find_on_battlefield_named(P0, "Citizen Token").unwrap();
    let chars = s1.characteristics(token).unwrap();
    assert_eq!(chars.colors.len(), 2);
    assert_eq!((s1.power(token), s1.toughness(token)), (Some(1), Some(1)));

    let draw = ability_index(&s, fountain, "Draw a card");
    assert!(
        activate(
            &s,
            P0,
            fountain,
            draw,
            vec![],
            untapping(vec![cub], &plains)
        )
        .is_err(),
        "two creatures"
    );
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            fountain,
            draw,
            vec![],
            untapping(vec![cub, lions], &plains),
        )
        .unwrap(),
    );
    assert_eq!(s2.player(P0).hand.len(), 1);
    assert!(!s2.object(lions).unwrap().tapped);
}

/// Halo Fountain: fifteen tapped creatures untapped win the game.
#[test]
fn halo_fountain_wins_with_fifteen_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HALO_FOUNTAIN])
        .battlefield(P0, &[PLAINS; 5])
        .battlefield_tapped(P0, &[BEAR_CUB; 15])
        .build();
    let fountain = s.find_on_battlefield(P0, &HALO_FOUNTAIN).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cubs = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let win = ability_index(&s, fountain, "You win the game");
    let paying = |cubs: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Untap(cubs)],
        ..Payment::tap(&plains)
    };
    assert!(
        activate(&s, P0, fountain, win, vec![], paying(cubs[..14].to_vec())).is_err(),
        "fourteen aren't enough"
    );
    let s = resolve_top(&activate(&s, P0, fountain, win, vec![], paying(cubs)).unwrap());
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);
}

/// Hold for Ransom: the enchanted creature can't attack or block; its
/// controller may pay {7} at sorcery speed so that the Aura's controller
/// sacrifices the Aura and draws a card (Hold for Ransom's ruling: it's
/// the creature's controller who activates it).
#[test]
fn hold_for_ransom_is_paid_off_by_the_creatures_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &HOLD_FOR_RANSOM, P1, &BEAR_CUB)
        .mana(P1, ManaType::Colorless, 7)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.cant_attack(bear));
    assert!(s.cant_block(bear));
    let index = ability_index(&s, bear, "Hold for Ransom's controller");
    // Only the creature's controller can activate it.
    assert!(activate(&s, P0, bear, index, vec![], Payment::default()).is_err());
    let hand = s.player(P0).hand.len();
    let other_hand = s.player(P1).hand.len();
    let s = resolve_top(&activate(&s, P1, bear, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &HOLD_FOR_RANSOM).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(
        s.player(P0).hand.len(),
        hand + 1,
        "the Aura's controller draws"
    );
    assert_eq!(s.player(P1).hand.len(), other_hand);
    assert!(!s.cant_attack(bear));
}

/// Angelic Observer: costs {1} less for each Citizen you control (rule 702.41).
#[test]
fn angelic_observer_costs_less_for_citizens() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P0, &[BACKUP_AGENT; 2])
        .hand(P0, &[ANGELIC_OBSERVER])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(
        try_cast(
            &s,
            P0,
            &ANGELIC_OBSERVER,
            vec![],
            Payment::tap(&plains[..3])
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_OBSERVER,
        vec![],
        Payment::tap(&plains),
    ));
    let angel = s.find_on_battlefield(P0, &ANGELIC_OBSERVER).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
}

/// Backup Agent: puts a +1/+1 counter on target creature when it enters.
#[test]
fn backup_agent_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 2])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BACKUP_AGENT])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &BACKUP_AGENT, vec![], Payment::tap(&plains)));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

/// Ballroom Brawlers: it and up to one other creature you control both
/// gain the one keyword chosen.
#[test]
fn ballroom_brawlers_gives_both_the_chosen_keyword() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BALLROOM_BRAWLERS, BEAR_CUB])
            .build()
    };
    for (choice, keyword, other) in [
        (0, Keyword::FirstStrike, Keyword::Lifelink),
        (1, Keyword::Lifelink, Keyword::FirstStrike),
    ] {
        let s = build();
        let brawlers = s.find_on_battlefield(P0, &BALLROOM_BRAWLERS).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = attack(&s, P0, &[brawlers], P1);
        let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
        let s = option(&resolve_top(&s), P0, choice);
        for id in [brawlers, cub] {
            assert!(s.has_keyword(id, keyword));
            assert!(!s.has_keyword(id, other));
        }
    }
    // Up to one: with no other creature chosen, only it gains the keyword.
    let s = build();
    let brawlers = s.find_on_battlefield(P0, &BALLROOM_BRAWLERS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[brawlers], P1);
    let s = choose_targets(&s, P0, vec![Target::Unchosen]);
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.has_keyword(brawlers, Keyword::FirstStrike));
    assert!(!s.has_keyword(cub, Keyword::FirstStrike));
}

/// Boon of Safety: a shield counter, then scry 1.
#[test]
fn boon_of_safety_shields_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, BEAR_CUB])
        .hand(P0, &[BOON_OF_SAFETY])
        .library(P0, &[FOREST, SWAMP])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &BOON_OF_SAFETY,
        vec![Target::Object(cub)],
        Payment::tap(&plains),
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(cub).unwrap().counter(&CounterKind::shield()), 1);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Brokers Initiate: {4}{G/U} makes its base power and toughness 5/5.
#[test]
fn brokers_initiate_becomes_five_five() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BROKERS_INITIATE, PLAINS, PLAINS, PLAINS, PLAINS, FOREST],
        )
        .battlefield(P0, &[PLAINS])
        .build();
    let initiate = s.find_on_battlefield(P0, &BROKERS_INITIATE).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let ability = ability_index(&s, initiate, "5/5");
    // Five Plains alone can't pay the hybrid {G/U}.
    assert!(activate(&s, P0, initiate, ability, vec![], Payment::tap(&plains)).is_err());
    let mut lands = plains[..4].to_vec();
    lands.push(forest);
    let s =
        resolve_top(&activate(&s, P0, initiate, ability, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!(
        (s.power(initiate), s.toughness(initiate)),
        (Some(5), Some(5))
    );
}

/// Buy Your Silence: exiles a nonland permanent (not a land); its controller
/// gets the Treasure.
#[test]
fn buy_your_silence_gives_its_controller_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[BUY_YOUR_SILENCE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BUY_YOUR_SILENCE,
            vec![Target::Object(forest)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUY_YOUR_SILENCE,
        vec![Target::Object(cub)],
        Payment::tap(&plains),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield_named(P1, "Treasure Token").is_some());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_none());
}

/// Celebrity Fencer: another creature entering under your control puts a
/// counter on it; it entering itself doesn't.
#[test]
fn celebrity_fencer_grows_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[CELEBRITY_FENCER, BEAR_CUB])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CELEBRITY_FENCER,
        vec![],
        Payment::tap(&plains),
    ));
    let fencer = s.find_on_battlefield(P0, &CELEBRITY_FENCER).unwrap();
    assert!(s.stack.is_empty());
    assert_eq!((s.power(fencer), s.toughness(fencer)), (Some(3), Some(2)));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests),
    )));
    assert_eq!((s.power(fencer), s.toughness(fencer)), (Some(4), Some(3)));
}

/// Dapper Shieldmate: enters with a shield counter; +2/+0 only on your turn.
#[test]
fn dapper_shieldmate_is_bigger_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[DAPPER_SHIELDMATE])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAPPER_SHIELDMATE,
        vec![],
        Payment::tap(&plains),
    ));
    let mate = s.find_on_battlefield(P0, &DAPPER_SHIELDMATE).unwrap();
    assert_eq!(s.object(mate).unwrap().counter(&CounterKind::shield()), 1);
    assert_eq!((s.power(mate), s.toughness(mate)), (Some(4), Some(2)));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DAPPER_SHIELDMATE])
        .build();
    let mate = theirs.find_on_battlefield(P0, &DAPPER_SHIELDMATE).unwrap();
    assert_eq!(
        (theirs.power(mate), theirs.toughness(mate)),
        (Some(2), Some(2))
    );
}

/// Depopulate: each player who controls a multicolored creature draws,
/// then every creature is destroyed.
#[test]
fn depopulate_draws_for_multicolored_controllers_then_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P0, &[GOOD_FORTUNE_UNICORN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DEPOPULATE])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &DEPOPULATE, vec![], Payment::tap(&plains)));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 0);
    assert!(s.find_on_battlefield(P0, &GOOD_FORTUNE_UNICORN).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());

    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P0, &[GOOD_FORTUNE_UNICORN])
        .battlefield(P1, &[GOOD_FORTUNE_UNICORN])
        .hand(P0, &[DEPOPULATE])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(&s, P0, &DEPOPULATE, vec![], Payment::tap(&plains)));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Gathering Throng: may fetch every other copy of itself.
#[test]
fn gathering_throng_fetches_all_copies() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[PLAINS; 3])
            .hand(P0, &[GATHERING_THRONG])
            .library(P0, &[GATHERING_THRONG, PLAINS, GATHERING_THRONG])
            .build()
    };
    let s = build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GATHERING_THRONG,
        vec![],
        Payment::tap(&plains),
    )));
    let s = option(&s, P0, 1);
    let copies: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(GATHERING_THRONG))
        .collect();
    let s = if s.pending.is_some() {
        choose(&s, P0, copies)
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);

    // Declined: nothing is fetched.
    let s = build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GATHERING_THRONG,
        vec![],
        Payment::tap(&plains),
    )));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Kill Shot: destroys an attacking creature only.
#[test]
fn kill_shot_destroys_only_attacking_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[KILL_SHOT])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &KILL_SHOT,
            vec![Target::Object(lions)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &KILL_SHOT,
        vec![Target::Object(cub)],
        Payment::tap(&plains),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Knockout Blow: 4 damage to an attacking or blocking creature and 2
/// life; {2} less if it targets a red creature.
#[test]
fn knockout_blow_hits_combat_creatures_and_is_cheaper_against_red() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P0, &[BEAR_CUB, RAGING_GOBLIN])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[KNOCKOUT_BLOW])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let goblin = s.find_on_battlefield(P0, &RAGING_GOBLIN).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[cub, goblin], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &KNOCKOUT_BLOW,
            vec![Target::Object(lions)],
            Payment::tap(&plains)
        )
        .is_err(),
        "not attacking or blocking"
    );
    // The Bear Cub costs the full {2}{W}.
    assert!(
        try_cast(
            &s,
            P0,
            &KNOCKOUT_BLOW,
            vec![Target::Object(cub)],
            Payment::tap(&plains[..1])
        )
        .is_err()
    );
    let hit = resolve_top(&cast(
        &s,
        P0,
        &KNOCKOUT_BLOW,
        vec![Target::Object(cub)],
        Payment::tap(&plains),
    ));
    assert!(hit.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(hit.player(P0).life, 22);
    // A red creature: just {W}.
    let hit = resolve_top(&cast(
        &s,
        P0,
        &KNOCKOUT_BLOW,
        vec![Target::Object(goblin)],
        Payment::tap(&plains[..1]),
    ));
    assert!(hit.find_in_graveyard(P0, &RAGING_GOBLIN).is_some());
}

/// Refuse to Yield: +2/+7 and untap.
#[test]
fn refuse_to_yield_pumps_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 2])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[REFUSE_TO_YIELD])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REFUSE_TO_YIELD,
        vec![Target::Object(cub)],
        Payment::tap(&plains),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(9)));
    assert!(!s.object(cub).unwrap().tapped);
}

/// Revelation of Power: +2/+2; with a counter on it, flying and lifelink too.
#[test]
fn revelation_of_power_grants_keywords_to_a_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[REVELATION_OF_POWER; 2])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVELATION_OF_POWER,
        vec![Target::Object(cub)],
        Payment::tap(&plains[..2]),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(!s.has_keyword(cub, Keyword::Flying));
    assert!(!s.has_keyword(cub, Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVELATION_OF_POWER,
        vec![Target::Object(lions)],
        Payment::tap(&plains[2..]),
    ));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(5), Some(4)));
    assert!(s.has_keyword(lions, Keyword::Flying));
    assert!(s.has_keyword(lions, Keyword::Lifelink));
}

/// Rumor Gatherer: scry 1 for each other creature entering; the second
/// time it resolves in a turn, draw instead.
#[test]
fn rumor_gatherer_scries_then_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[RUMOR_GATHERER])
        .hand(P0, &[BEAR_CUB; 2])
        .library(P0, &[PLAINS; 5])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = cast_from(&s, P0, cub, vec![], Payment::tap(&forests[..2])).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[2..]),
    )));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 1, "drew instead of scrying");
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Rumor Gatherer: only the second resolution this turn draws; the third
/// scries again.
#[test]
fn rumor_gatherer_scries_again_the_third_time() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 6])
        .battlefield(P0, &[RUMOR_GATHERER])
        .hand(P0, &[BEAR_CUB; 3])
        .library(P0, &[PLAINS; 5])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = keep_all(&resolve_top(&resolve_top(
        &cast_from(&s, P0, cub, vec![], Payment::tap(&forests[..2])).unwrap(),
    )));
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, cub, vec![], Payment::tap(&forests[2..4])).unwrap(),
    ));
    assert_eq!(s.player(P0).library.len(), 4, "the second draws");
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, cub, vec![], Payment::tap(&forests[4..])).unwrap(),
    ));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "the third scries: {:?}",
        s.pending
    );
    assert_eq!(s.player(P0).library.len(), 4, "no draw the third time");
}

/// Sky Crier: {3}{W} makes you and target opponent each draw.
#[test]
fn sky_crier_draws_for_both_players() {
    let s = Scenario::new()
        .battlefield(P0, &[SKY_CRIER, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, &[FOREST; 2])
        .library(P1, &[FOREST; 2])
        .build();
    let crier = s.find_on_battlefield(P0, &SKY_CRIER).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(s.has_keyword(crier, Keyword::Flying));
    assert!(s.has_keyword(crier, Keyword::Lifelink));
    let ability = ability_index(&s, crier, "each draw a card");
    assert!(
        activate(
            &s,
            P0,
            crier,
            ability,
            vec![Target::Player(P0)],
            Payment::tap(&plains)
        )
        .is_err(),
        "an opponent"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crier,
            ability,
            vec![Target::Player(P1)],
            Payment::tap(&plains),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Speakeasy Server: gains 1 life for each other creature you control.
#[test]
fn speakeasy_server_gains_life_for_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P0, &[BEAR_CUB; 2])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SPEAKEASY_SERVER])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SPEAKEASY_SERVER,
        vec![],
        Payment::tap(&plains),
    )));
    assert_eq!(s.player(P0).life, 22);
}

/// Citizen's Crowbar: enters with a Citizen it attaches itself to (+1/+1).
#[test]
fn citizens_crowbar_makes_and_equips_a_citizen() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 2])
        .hand(P0, &[CITIZENS_CROWBAR])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CITIZENS_CROWBAR,
        vec![],
        Payment::tap(&plains),
    )));
    let crowbar = s.find_on_battlefield(P0, &CITIZENS_CROWBAR).unwrap();
    let citizen = s.find_on_battlefield_named(P0, "Citizen Token").unwrap();
    assert_eq!(s.object(crowbar).unwrap().attached_to, Some(citizen));
    assert_eq!((s.power(citizen), s.toughness(citizen)), (Some(2), Some(2)));
}

/// Citizen's Crowbar: the equipped creature can pay {W}, {T}, sacrifice the
/// Crowbar to destroy an artifact or enchantment (and nothing else).
#[test]
fn citizens_crowbar_destroys_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, BACKUP_AGENT])
        .attached(P0, &CITIZENS_CROWBAR, P0, &BACKUP_AGENT)
        .battlefield(P1, &[CITIZENS_CROWBAR, BEAR_CUB])
        .build();
    let agent = s.find_on_battlefield(P0, &BACKUP_AGENT).unwrap();
    let mine = s.find_on_battlefield(P0, &CITIZENS_CROWBAR).unwrap();
    let theirs = s.find_on_battlefield(P1, &CITIZENS_CROWBAR).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let ability = ability_index(&s, agent, "Destroy target artifact or enchantment");
    let paying = Payment {
        additional: vec![AdditionalCost::Sacrifice(mine)],
        ..Payment::tap(&plains)
    };
    assert!(
        activate(
            &s,
            P0,
            agent,
            ability,
            vec![Target::Object(cub)],
            paying.clone()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(&s, P0, agent, ability, vec![Target::Object(theirs)], paying).unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &CITIZENS_CROWBAR).is_some());
    assert!(s.find_in_graveyard(P1, &CITIZENS_CROWBAR).is_some());
    assert!(s.object(agent).unwrap().tapped);
}

/// Mage's Attendant: its Wizard token can counter a noncreature spell
/// unless its controller pays {1}.
#[test]
fn mages_attendant_wizard_counters_a_noncreature_spell() {
    let run = |pays: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[PLAINS; 6])
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[MAGES_ATTENDANT, BOON_OF_SAFETY])
            .library(P0, &[FOREST; 3])
            .build();
        let plains = s.find_all_on_battlefield(P0, &PLAINS);
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &MAGES_ATTENDANT,
            vec![],
            Payment::tap(&plains[..3]),
        )));
        let wizard = s.find_on_battlefield_named(P0, "Wizard Token").unwrap();
        assert_eq!((s.power(wizard), s.toughness(wizard)), (Some(1), Some(1)));
        let s = cast(
            &s,
            P0,
            &BOON_OF_SAFETY,
            vec![Target::Object(cub)],
            Payment::tap(&plains[3..4]),
        );
        let boon = spell_at(&s, 0);
        let counter = ability_index(&s, wizard, "Counter target noncreature spell");
        let s = activate(
            &s,
            P0,
            wizard,
            counter,
            vec![Target::Object(boon)],
            Payment::tap(&plains[4..5]),
        )
        .unwrap();
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield_named(P0, "Wizard Token").is_none());
        let s = pay(&s, P0, pays.then(|| Payment::tap(&plains[5..])));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        (s, cub)
    };
    let (s, cub) = run(false);
    assert_eq!(s.object(cub).unwrap().counter(&CounterKind::shield()), 0);
    let (s, cub) = run(true);
    assert_eq!(s.object(cub).unwrap().counter(&CounterKind::shield()), 1);
}

/// Mage's Attendant: the Wizard can't target a creature spell.
#[test]
fn mages_attendant_wizard_ignores_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[MAGES_ATTENDANT, BEAR_CUB])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MAGES_ATTENDANT,
        vec![],
        Payment::tap(&plains),
    )));
    let wizard = s.find_on_battlefield_named(P0, "Wizard Token").unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests[..2]));
    let cub = spell_at(&s, 0);
    let counter = ability_index(&s, wizard, "Counter target noncreature spell");
    assert!(
        activate(
            &s,
            P0,
            wizard,
            counter,
            vec![Target::Object(cub)],
            Payment::tap(&forests[2..])
        )
        .is_err()
    );
}

/// Patch Up: up to three creature cards with total mana value 3 or less
/// from your graveyard.
#[test]
fn patch_up_returns_creatures_with_total_mana_value_three() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 3])
        .graveyard(P0, &[BEAR_CUB, RAGING_GOBLIN, SAVANNAH_LIONS])
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[PATCH_UP])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let goblin = s.find_in_graveyard(P0, &RAGING_GOBLIN).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let patch = |targets: Vec<ObjectId>| {
        try_cast(
            &s,
            P0,
            &PATCH_UP,
            targets.into_iter().map(Target::Object).collect(),
            Payment::tap(&plains),
        )
    };
    assert!(patch(vec![cub, goblin, lions]).is_err(), "total 4");
    assert!(patch(vec![theirs]).is_err(), "their graveyard");
    let done = resolve_top(&patch(vec![cub, lions]).unwrap());
    assert!(done.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(done.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(done.find_in_graveyard(P0, &RAGING_GOBLIN).is_some());
    let done = resolve_top(&patch(vec![goblin, lions]).unwrap());
    assert!(done.find_on_battlefield(P0, &RAGING_GOBLIN).is_some());
    assert!(done.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Extraction Specialist: returns a creature card with mana value 2 or
/// less; that creature can't attack or block while you control it.
#[test]
fn extraction_specialist_returns_a_creature_that_cant_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 3])
        .graveyard(P0, &[BEAR_CUB, SHIVAN_DRAGON])
        .hand(P0, &[EXTRACTION_SPECIALIST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let dragon = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXTRACTION_SPECIALIST,
        vec![],
        Payment::tap(&plains),
    ));
    // Mana value 6 isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(dragon)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let specialist = s.find_on_battlefield(P0, &EXTRACTION_SPECIALIST).unwrap();
    assert!(s.has_keyword(specialist, Keyword::Lifelink));
    // Next turn it can't attack, though the Specialist can.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let declare = |attackers: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                attackers
                    .iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&[cub]).is_err());
    assert!(declare(&[specialist]).is_ok());
}

/// Illuminator Virtuoso: connives when a spell you control targets it, not
/// when an ability does.
#[test]
fn illuminator_virtuoso_connives_when_targeted_by_your_spell() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[PLAINS; 4])
            .battlefield(P0, &[ILLUMINATOR_VIRTUOSO])
            .hand(P0, &[REFUSE_TO_YIELD, BACKUP_AGENT])
            .library(P0, &[BEAR_CUB, PLAINS])
            .build()
    };
    let s = position();
    let virtuoso = s.find_on_battlefield(P0, &ILLUMINATOR_VIRTUOSO).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(
        &s,
        P0,
        &REFUSE_TO_YIELD,
        vec![Target::Object(virtuoso)],
        Payment::tap(&plains[..2]),
    );
    // The connive trigger is above the spell.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew a card");
    let drawn = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![drawn])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(
        s.object(virtuoso)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1,
        "discarded a nonland card"
    );

    // An ability targeting it doesn't trigger it.
    let s = position();
    let virtuoso = s.find_on_battlefield(P0, &ILLUMINATOR_VIRTUOSO).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BACKUP_AGENT,
        vec![],
        Payment::tap(&plains[..2]),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(virtuoso)]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Mysterious Limousine: exiles a creature when it enters or attacks and
/// returns the other exiled card; leaving returns everything.
#[test]
fn mysterious_limousine_exiles_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 8])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, RAGING_GOBLIN])
        .hand(P0, &[MYSTERIOUS_LIMOUSINE, KILL_SHOT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTERIOUS_LIMOUSINE,
        vec![],
        Payment::tap(&plains[..5]),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &RAGING_GOBLIN).is_some());

    // Next turn, crew it and attack: the Goblin is exiled and the Lions
    // come back.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let limo = s.find_on_battlefield(P0, &MYSTERIOUS_LIMOUSINE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let goblin = s.find_on_battlefield(P1, &RAGING_GOBLIN).unwrap();
    let crew = ability_index(&s, limo, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            limo,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![cub])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[limo], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    assert!(s.find_on_battlefield(P1, &RAGING_GOBLIN).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());

    // Leaving the battlefield returns the Goblin.
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KILL_SHOT,
        vec![Target::Object(limo)],
        Payment::tap(&plains[..3]),
    ));
    assert!(s.find_in_graveyard(P0, &MYSTERIOUS_LIMOUSINE).is_some());
    assert!(s.find_on_battlefield(P1, &RAGING_GOBLIN).is_some());
}

/// Sanctuary Warden: enters with two shield counters; entering or attacking,
/// it may remove a counter to draw and make a Citizen.
#[test]
fn sanctuary_warden_removes_a_counter_to_draw_and_make_a_citizen() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[PLAINS; 6])
            .hand(P0, &[SANCTUARY_WARDEN])
            .library(P0, &[FOREST; 3])
            .build()
    };
    let s = build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SANCTUARY_WARDEN,
        vec![],
        Payment::tap(&plains),
    )));
    let warden = s.find_on_battlefield(P0, &SANCTUARY_WARDEN).unwrap();
    assert_eq!(s.object(warden).unwrap().counter(&CounterKind::shield()), 2);
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![warden])
    } else {
        s
    };
    assert_eq!(s.object(warden).unwrap().counter(&CounterKind::shield()), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Citizen Token").is_some());

    // Declined: nothing happens.
    let s = build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SANCTUARY_WARDEN,
        vec![],
        Payment::tap(&plains),
    )));
    let s = option(&s, P0, 0);
    let warden = s.find_on_battlefield(P0, &SANCTUARY_WARDEN).unwrap();
    assert_eq!(s.object(warden).unwrap().counter(&CounterKind::shield()), 2);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert!(s.find_on_battlefield_named(P0, "Citizen Token").is_none());
}

/// Sanctuary Warden: attacking asks again, and a planeswalker's loyalty
/// counter can be the one removed.
#[test]
fn sanctuary_warden_attacks_and_removes_a_loyalty_counter() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SANCTUARY_WARDEN, ELSPETH_RESPLENDENT])
        .library(P0, &[FOREST; 3])
        .build();
    let warden = s.find_on_battlefield(P0, &SANCTUARY_WARDEN).unwrap();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_RESPLENDENT).unwrap();
    let s = attack(&s, P0, &[warden], P1);
    let s = option(&resolve_top(&s), P0, 1);
    // Two candidates: the planeswalker is chosen. (The Warden has no
    // counters in a Scenario.)
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![elspeth])
    } else {
        s
    };
    assert_eq!(s.object(elspeth).unwrap().counter(&CounterKind::Loyalty), 4);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Citizen Token").is_some());
}

/// Elspeth Resplendent +1: a +1/+1 counter and one keyword counter.
#[test]
fn elspeth_resplendent_plus_one_adds_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_RESPLENDENT, BEAR_CUB])
        .build();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_RESPLENDENT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plus = ability_index(&s, elspeth, "+1:");
    for (choice, keyword) in [
        (0, Keyword::Flying),
        (1, Keyword::FirstStrike),
        (2, Keyword::Lifelink),
        (3, Keyword::Vigilance),
    ] {
        let t = activate(
            &s,
            P0,
            elspeth,
            plus,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap();
        let t = option(&resolve_top(&t), P0, choice);
        assert_eq!((t.power(cub), t.toughness(cub)), (Some(3), Some(3)));
        assert!(t.has_keyword(cub, keyword), "{keyword:?}");
        assert_eq!(t.object(elspeth).unwrap().counter(&CounterKind::Loyalty), 6);
    }
    // Up to one: no target, no counters.
    let t = resolve_top(
        &activate(
            &s,
            P0,
            elspeth,
            plus,
            vec![Target::Unchosen],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.pending.is_none());
    assert_eq!((t.power(cub), t.toughness(cub)), (Some(2), Some(2)));
}

/// Elspeth Resplendent −3: a permanent card with mana value 3 or less from
/// the top seven enters with a shield counter; the rest go to the bottom.
#[test]
fn elspeth_resplendent_minus_three_puts_a_permanent_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_RESPLENDENT])
        .library(
            P0,
            &[
                SHIVAN_DRAGON,
                LIGHTNING_BOLT,
                BEAR_CUB,
                PLAINS,
                FOREST,
                FOREST,
                FOREST,
                SWAMP,
            ],
        )
        .build();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_RESPLENDENT).unwrap();
    let dragon = find_in_library(&s, P0, &SHIVAN_DRAGON).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let minus = ability_index(&s, elspeth, "−3:");
    let s = resolve_top(&activate(&s, P0, elspeth, minus, vec![], Payment::default()).unwrap());
    // Mana value 6 and an instant aren't legal.
    for illegal in [dragon, bolt] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![illegal]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose(&s, P0, vec![cub]);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(cub).unwrap().counter(&CounterKind::shield()), 1);
    assert_eq!(s.player(P0).library.len(), 7);
    assert!(find_in_library(&s, P0, &SWAMP).is_some());
    assert_eq!(s.object(elspeth).unwrap().counter(&CounterKind::Loyalty), 2);
}

/// Elspeth Resplendent −7: five 3/3 flying Angels.
#[test]
fn elspeth_resplendent_minus_seven_makes_five_angels() {
    let s = Scenario::new()
        .battlefield(P0, &[ELSPETH_RESPLENDENT])
        .counters(P0, &ELSPETH_RESPLENDENT, CounterKind::Loyalty, 2)
        .build();
    let elspeth = s.find_on_battlefield(P0, &ELSPETH_RESPLENDENT).unwrap();
    let minus = ability_index(&s, elspeth, "−7:");
    let s = resolve_top(&activate(&s, P0, elspeth, minus, vec![], Payment::default()).unwrap());
    let angels: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Angel Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(angels.len(), 5);
    for angel in angels {
        assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
        assert!(s.has_keyword(angel, Keyword::Flying));
    }
}

/// Rabble Rousing: attacking makes a Citizen per attacker; with ten or more
/// creatures then, you may play the hidden card for free.
#[test]
fn rabble_rousing_makes_citizens_and_plays_the_hidden_card() {
    let play = |cubs: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[PLAINS; 5])
            .battlefield(P0, &vec![BEAR_CUB; cubs])
            .hand(P0, &[RABBLE_ROUSING])
            .library(P0, &[FOREST, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
            .build();
        let plains = s.find_all_on_battlefield(P0, &PLAINS);
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &RABBLE_ROUSING,
            vec![],
            Payment::tap(&plains),
        )));
        let s = choose(&s, P0, vec![forest]);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let cubs = s.find_all_on_battlefield(P0, &BEAR_CUB);
        attack(&s, P0, &cubs[..2], P1)
    };
    // Ten creatures once the two Citizens are there (8 + 2): offered.
    let s = resolve_top(&play(8));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Citizen Token")
            .count(),
        2
    );
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Declined.
    let s = resolve_top(&play(8));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    // Nine: no offer.
    let s = resolve_top(&play(7));
    assert!(s.pending.is_none());
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Citizen Token")
            .count(),
        2
    );
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

/// Swooping Protector: flash, flying, enters with a shield counter.
#[test]
fn swooping_protector_enters_with_a_shield_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[SWOOPING_PROTECTOR])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWOOPING_PROTECTOR,
        vec![],
        Payment::tap(&plains),
    ));
    let bird = s.find_on_battlefield(P0, &SWOOPING_PROTECTOR).unwrap();
    assert_eq!(s.object(bird).unwrap().counter(&CounterKind::shield()), 1);
    assert!(s.has_keyword(bird, Keyword::Flash));
    assert!(s.has_keyword(bird, Keyword::Flying));
}
