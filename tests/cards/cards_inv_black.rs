//! Behaviour tests for the black Invasion (INV) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::mana::Color;

use mtg_engine::*;

/// Color decisions answer in WUBRG order.
const CARDS_03B_WHITE: usize = 0;

const CARDS_03B_RED: usize = 3;

fn cards_03b_pay(kick: bool) -> Payment {
    Payment {
        additional: if kick {
            vec![AdditionalCost::Kicker { times: 1 }]
        } else {
            vec![]
        },
        ..Payment::from_pool()
    }
}

fn cards_03b_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

#[test]
fn addle_takes_only_a_card_of_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[ADDLE])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADDLE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, CARDS_03B_RED);
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn addle_with_no_card_of_the_color_discards_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ADDLE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ADDLE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, CARDS_03B_WHITE);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn agonizing_demise_damages_the_controller_only_if_kicked() {
    for (kick, life) in [(false, 20), (true, 17)] {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT, DRUDGE_SKELETONS])
            .hand(P0, &[AGONIZING_DEMISE])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let giant = cards_03b_on(&s, P1, &HILL_GIANT);
        let skeletons = cards_03b_on(&s, P1, &DRUDGE_SKELETONS);
        assert!(
            try_cast(
                &s,
                P0,
                &AGONIZING_DEMISE,
                vec![Target::Object(skeletons)],
                cards_03b_pay(kick)
            )
            .is_err()
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &AGONIZING_DEMISE,
            vec![Target::Object(giant)],
            cards_03b_pay(kick),
        ));
        assert!(s.object(giant).is_none());
        assert_eq!(s.player(P1).life, life);
    }
}

#[test]
fn andradite_leech_taxes_your_black_spells_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[ANDRADITE_LEECH])
        .hand(P0, &[DRUDGE_SKELETONS])
        .mana(P0, ManaType::Black, 2)
        .build();
    // Skeletons cost {1}{B}, plus {B}.
    assert!(try_cast(&s, P0, &DRUDGE_SKELETONS, vec![], Payment::from_pool()).is_err());
    let leech = cards_03b_on(&s, P0, &ANDRADITE_LEECH);
    let i = ability_index(&s, leech, "+1/+1");
    let s = activate(&s, P0, leech, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(leech), Some(3));
}

#[test]
fn annihilate_destroys_a_nonblack_creature_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, DRUDGE_SKELETONS])
        .hand(P0, &[ANNIHILATE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 5)
        .build();
    let skeletons = cards_03b_on(&s, P1, &DRUDGE_SKELETONS);
    let giant = cards_03b_on(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &ANNIHILATE,
            vec![Target::Object(skeletons)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANNIHILATE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn bog_initiate_turns_one_mana_into_black() {
    let s = Scenario::new()
        .battlefield(P0, &[BOG_INITIATE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = cards_03b_on(&s, P0, &BOG_INITIATE);
    let i = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate_for_mana(&s, P0, id, i, Payment::from_pool(), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

#[test]
fn crypt_angel_returns_a_blue_or_red_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[CRYPT_ANGEL])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &CRYPT_ANGEL, vec![], Payment::from_pool()));
    let angel = cards_03b_on(&s, P0, &CRYPT_ANGEL);
    assert!(s.has_keyword(angel, Keyword::Flying));
    let s = if s.pending.is_some() {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn defiling_tears_blackens_pumps_and_grants_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DEFILING_TEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = cards_03b_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFILING_TEARS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(bears).unwrap();
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!((c.power, c.toughness), (Some(3), Some(1)));
    let i = ability_index(&s, bears, "Regenerate this creature");
    let s = activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap();
    assert!(resolve_top(&s).stack.is_empty());
}

#[test]
fn desperate_research_takes_all_of_the_name_and_exiles_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[DESPERATE_RESEARCH])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                GRIZZLY_BEARS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESPERATE_RESEARCH,
        vec![],
        Payment::from_pool(),
    ));
    // A basic land card name can't be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Island".into()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = name(&s, P0, "Grizzly Bears");
    assert_eq!(
        s.player(P0)
            .hand
            .iter()
            .filter(|id| s.object(**id).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
            .count(),
        2
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn devouring_strossus_demands_a_creature_each_upkeep_and_regenerates() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DEVOURING_STROSSUS, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let strossus = cards_03b_on(&s, P0, &DEVOURING_STROSSUS);
    assert!(s.has_keyword(strossus, Keyword::Flying));
    assert!(s.has_keyword(strossus, Keyword::Trample));
    let bears = cards_03b_on(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, strossus, "Regenerate");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let after = act(&s, GameAction::pass(P1));
    let after = activate(&after, P0, strossus, i, vec![], paid).unwrap();
    let after = resolve_top(&after);
    assert!(after.object(bears).is_none());

    // In the upkeep the Strossus is the only other choice.
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert!(s.object(bears).is_none());
    assert!(s.object(strossus).is_some());
}

#[test]
fn dredge_sacrifices_a_creature_or_land_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[DREDGE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 1)
        .build();
    let forest = cards_03b_on(&s, P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &DREDGE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(forest).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn duskwalker_kicked_gets_counters_and_fear() {
    for kick in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[DUSKWALKER])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = resolve_top(&cast(&s, P0, &DUSKWALKER, vec![], cards_03b_pay(kick)));
        let id = cards_03b_on(&s, P0, &DUSKWALKER);
        assert_eq!(s.power(id), Some(if kick { 3 } else { 1 }));
        assert_eq!(s.has_keyword(id, Keyword::Fear), kick);
    }
}

#[test]
fn exotic_curse_counts_your_basic_land_types() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[HILL_GIANT, ISLAND])
        .hand(P0, &[EXOTIC_CURSE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = cards_03b_on(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXOTIC_CURSE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(giant).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
}

#[test]
fn firescreamer_pumps_with_red() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRESCREAMER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = cards_03b_on(&s, P0, &FIRESCREAMER);
    let i = ability_index(&s, id, "+1/+0");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).power(id), Some(3));
}

#[test]
fn hypnotic_cloud_discards_one_or_three() {
    for (kick, left) in [(false, 3), (true, 1)] {
        let s = Scenario::new()
            .hand(P0, &[HYPNOTIC_CLOUD])
            .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, ISLAND, FOREST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &HYPNOTIC_CLOUD,
            vec![Target::Player(P1)],
            cards_03b_pay(kick),
        ));
        let n = if kick { 3 } else { 1 };
        let picks: Vec<_> = s.player(P1).hand.iter().copied().take(n).collect();
        let s = choose(&s, P1, picks);
        assert_eq!(s.player(P1).hand.len(), left);
    }
}

#[test]
fn marauding_knight_grows_with_opposing_plains() {
    let s = Scenario::new()
        .battlefield(P0, &[MARAUDING_KNIGHT, PLAINS])
        .battlefield(P1, &[PLAINS, PLAINS, ISLAND])
        .build();
    let id = cards_03b_on(&s, P0, &MARAUDING_KNIGHT);
    let c = s.characteristics(id).unwrap();
    assert_eq!((c.power, c.toughness), (Some(4), Some(4)));
}

#[test]
fn marauding_knight_has_protection_from_white() {
    let s = Scenario::new()
        .battlefield(P0, &[MARAUDING_KNIGHT])
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .mana(P0, ManaType::White, 1)
        .build();
    let id = cards_03b_on(&s, P0, &MARAUDING_KNIGHT);
    assert!(
        try_cast(
            &s,
            P0,
            &SWORDS_TO_PLOWSHARES,
            vec![Target::Object(id)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// `player` activates the ability of `source` whose text holds `fragment`,
/// paying from the pool.
fn cards_04_use(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, player, source, i, targets, Payment::from_pool())
}

/// P0 (at declare attackers) attacks with `attacker` and P1 blocks it with
/// `blocker`; the triggers are on the stack.
fn cards_04_blocked(s: &GameState, attacker: ObjectId, blocker: ObjectId) -> GameState {
    let s = attack(s, P0, &[attacker], P1);
    let s = to_declare_blockers(&s);
    block(&s, P1, blocker, attacker)
}

#[test]
fn mourning_shrinks_and_returns_only_for_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MOURNING])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOURNING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(1));
    assert_eq!(s.toughness(giant), Some(3));
    let aura = s.find_on_battlefield(P0, &MOURNING).unwrap();
    // Ruling: only its controller can activate it, even on an opponent's creature.
    let passed = act(&s, GameAction::pass(P0));
    let passed = Scenario::new().mana(P1, ManaType::Black, 1).add_to(&passed);
    assert!(cards_04_use(&passed, P1, aura, "Return this Aura", vec![]).is_err());
    let s = resolve_top(&cards_04_use(&s, P0, aura, "Return this Aura", vec![]).unwrap());
    assert!(s.find_in_hand(P0, &MOURNING).is_some());
    assert_eq!(s.power(giant), Some(3));
}

#[test]
fn nightscape_apprentice_puts_back_your_own_creature_and_grants_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTSCAPE_APPRENTICE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let apprentice = s.find_on_battlefield(P0, &NIGHTSCAPE_APPRENTICE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(cards_04_use(&s, P0, apprentice, "library", vec![Target::Object(giant)]).is_err());
    let back = resolve_top(
        &cards_04_use(&s, P0, apprentice, "library", vec![Target::Object(bears)]).unwrap(),
    );
    assert!(back.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let top = back.player(P0).library.first().copied().unwrap();
    assert_eq!(
        back.object(top).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS)
    );
    let strike = resolve_top(
        &cards_04_use(
            &s,
            P0,
            apprentice,
            "first strike",
            vec![Target::Object(giant)],
        )
        .unwrap(),
    );
    assert!(strike.has_keyword(giant, Keyword::FirstStrike));
}

#[test]
fn nightscape_master_bounces_and_burns() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTSCAPE_MASTER])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let master = s.find_on_battlefield(P0, &NIGHTSCAPE_MASTER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bounced = resolve_top(
        &cards_04_use(&s, P0, master, "owner's hand", vec![Target::Object(giant)]).unwrap(),
    );
    assert!(bounced.find_in_hand(P1, &HILL_GIANT).is_some());
    let burned = resolve_top(
        &cards_04_use(&s, P0, master, "2 damage", vec![Target::Object(bears)]).unwrap(),
    );
    assert!(burned.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn phyrexian_battleflies_pumps_no_more_than_twice_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_BATTLEFLIES])
        .mana(P0, ManaType::Black, 3)
        .build();
    let flies = s.find_on_battlefield(P0, &PHYREXIAN_BATTLEFLIES).unwrap();
    assert!(s.has_keyword(flies, Keyword::Flying));
    let s = resolve_top(&cards_04_use(&s, P0, flies, "+1/+0", vec![]).unwrap());
    let s = resolve_top(&cards_04_use(&s, P0, flies, "+1/+0", vec![]).unwrap());
    assert_eq!(s.power(flies), Some(2));
    assert!(cards_04_use(&s, P0, flies, "+1/+0", vec![]).is_err());
}

#[test]
fn phyrexian_delver_reanimates_and_costs_life() {
    let s = Scenario::new()
        .hand(P0, &[PHYREXIAN_DELVER])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_DELVER,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(angel)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 16);
}

#[test]
fn phyrexian_infiltrator_exchanges_control() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_INFILTRATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let me = s.find_on_battlefield(P0, &PHYREXIAN_INFILTRATOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let swapped =
        resolve_top(&cards_04_use(&s, P0, me, "Exchange", vec![Target::Object(giant)]).unwrap());
    assert!(swapped.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(
        swapped
            .find_on_battlefield(P1, &PHYREXIAN_INFILTRATOR)
            .is_some()
    );
    // Ruling: no effect if the same player controls both.
    let same =
        resolve_top(&cards_04_use(&s, P0, me, "Exchange", vec![Target::Object(bears)]).unwrap());
    assert!(
        same.find_on_battlefield(P0, &PHYREXIAN_INFILTRATOR)
            .is_some()
    );
    assert!(same.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn phyrexian_reaper_destroys_a_green_blocker_past_regeneration() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHYREXIAN_REAPER])
        .battlefield(P1, &[RIVER_BOA, HILL_GIANT])
        .mana(P1, ManaType::Green, 1)
        .build();
    let reaper = s.find_on_battlefield(P0, &PHYREXIAN_REAPER).unwrap();
    let boa = s.find_on_battlefield(P1, &RIVER_BOA).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let blocked = cards_04_blocked(&s, reaper, boa);
    assert_eq!(blocked.stack.len(), 1);
    let done = resolve_top(&blocked);
    assert!(done.find_in_graveyard(P1, &RIVER_BOA).is_some());
    let other = cards_04_blocked(&s, reaper, giant);
    assert!(other.stack.is_empty(), "a red blocker doesn't trigger it");
}

#[test]
fn phyrexian_slayer_destroys_a_white_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHYREXIAN_SLAYER])
        .battlefield(P1, &[SERRA_ANGEL, AIR_ELEMENTAL])
        .build();
    let slayer = s.find_on_battlefield(P0, &PHYREXIAN_SLAYER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let elemental = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let done = resolve_top(&cards_04_blocked(&s, slayer, angel));
    assert!(done.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(cards_04_blocked(&s, slayer, elemental).stack.is_empty());
}

#[test]
fn plague_spitter_damages_everything_on_your_upkeep_and_when_it_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[PLAGUE_SPITTER, LLANOWAR_ELVES, HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.object(giant).unwrap().damage, 1);

    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[PLAGUE_SPITTER, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .build();
    let spitter = s.find_on_battlefield(P1, &PLAGUE_SPITTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(spitter)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
}

#[test]
fn scavenged_weaponry_draws_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SCAVENGED_WEAPONRY])
        .library(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCAVENGED_WEAPONRY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

#[test]
fn tainted_well_draws_and_makes_the_land_a_swamp() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[TAINTED_WELL])
        .library(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAINTED_WELL,
        vec![Target::Object(land)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    let c = s.characteristics(land).unwrap();
    assert!(c.has_subtype("Swamp"));
    assert!(!c.has_subtype("Forest"));
}

#[test]
fn trench_wurm_destroys_only_nonbasic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[TRENCH_WURM])
        .battlefield(P1, &[SHIVAN_OASIS, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let wurm = s.find_on_battlefield(P0, &TRENCH_WURM).unwrap();
    let oasis = s.find_on_battlefield(P1, &SHIVAN_OASIS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(cards_04_use(&s, P0, wurm, "nonbasic", vec![Target::Object(forest)]).is_err());
    let s =
        resolve_top(&cards_04_use(&s, P0, wurm, "nonbasic", vec![Target::Object(oasis)]).unwrap());
    assert!(s.find_in_graveyard(P1, &SHIVAN_OASIS).is_some());
}

#[test]
fn tsabos_decree_strips_the_chosen_type_from_hand_and_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .hand(P1, &[ELVISH_CHAMPION, HILL_GIANT])
        .hand(P0, &[TSABOS_DECREE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TSABOS_DECREE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Elf");
    assert!(s.find_in_graveyard(P1, &ELVISH_CHAMPION).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

#[test]
fn twilights_call_returns_every_creature_card_to_its_owner_with_flash_for_two_more() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[TWILIGHTS_CALL])
        .active_player(P1)
        .step(Step::Upkeep)
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(&s, P0, &TWILIGHTS_CALL, vec![], Payment::from_pool()).is_err(),
        "not at instant speed without the surcharge"
    );
    let surcharge = Payment {
        additional: vec![AdditionalCost::FlashSurcharge],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &TWILIGHTS_CALL, vec![], surcharge));
    assert!(s.player(P0).mana_pool.is_empty());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn urborg_emissary_bounces_a_permanent_only_when_kicked() {
    let start = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[URBORG_EMISSARY])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = start.find_on_battlefield(P1, &FOREST).unwrap();
    let plain = resolve_top(&cast(
        &start,
        P0,
        &URBORG_EMISSARY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.pending.is_none() && plain.stack.is_empty());
    let kick = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&start, P0, &URBORG_EMISSARY, vec![], kick));
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Object(forest)]),
        None => s,
    };
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

#[test]
fn urborg_phantom_cannot_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[URBORG_PHANTOM])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let phantom = s.find_on_battlefield(P1, &URBORG_PHANTOM).unwrap();
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(phantom, bears)]).is_err());
}

#[test]
fn urborg_phantom_prevents_combat_damage_both_ways() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[URBORG_PHANTOM])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let phantom = s.find_on_battlefield(P0, &URBORG_PHANTOM).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cards_04_blocked(&s, phantom, giant);
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = resolve_top(&cards_04_use(&s, P0, phantom, "Prevent", vec![]).unwrap());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P0, &URBORG_PHANTOM).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

#[test]
fn urborg_shambler_shrinks_other_black_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[URBORG_SHAMBLER, PHYREXIAN_SLAYER, GRIZZLY_BEARS])
        .battlefield(P1, &[PHYREXIAN_SLAYER])
        .build();
    let shambler = s.find_on_battlefield(P0, &URBORG_SHAMBLER).unwrap();
    assert_eq!(
        (s.power(shambler), s.toughness(shambler)),
        (Some(4), Some(3))
    );
    for p in [P0, P1] {
        let slayer = s.find_on_battlefield(p, &PHYREXIAN_SLAYER).unwrap();
        assert_eq!((s.power(slayer), s.toughness(slayer)), (Some(1), Some(1)));
    }
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2));
}

#[test]
fn urborg_skeleton_enters_with_a_counter_if_kicked_and_regenerates() {
    let start = Scenario::new()
        .hand(P0, &[URBORG_SKELETON])
        .mana(P0, ManaType::Black, 5)
        .build();
    let plain = resolve_top(&cast(
        &start,
        P0,
        &URBORG_SKELETON,
        vec![],
        Payment::from_pool(),
    ));
    let skeleton = plain.find_on_battlefield(P0, &URBORG_SKELETON).unwrap();
    assert_eq!(plain.power(skeleton), Some(0));
    let kick = Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&start, P0, &URBORG_SKELETON, vec![], kick));
    let skeleton = s.find_on_battlefield(P0, &URBORG_SKELETON).unwrap();
    assert_eq!(
        (s.power(skeleton), s.toughness(skeleton)),
        (Some(1), Some(2))
    );
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let s = resolve_top(&cards_04_use(&s, P0, skeleton, "Regenerate", vec![]).unwrap());
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(skeleton)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &URBORG_SKELETON).is_some());
}

#[test]
fn yawgmoths_agenda_plays_from_the_graveyard_one_spell_a_turn_and_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[YAWGMOTHS_AGENDA])
        .graveyard(P0, &[LIGHTNING_BOLT, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    exiled(&s, &LIGHTNING_BOLT);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Ruling: spells cast before it entered count, and it exiles itself.
#[test]
fn yawgmoths_agenda_counts_the_spell_that_cast_it_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[YAWGMOTHS_AGENDA, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YAWGMOTHS_AGENDA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[YAWGMOTHS_AGENDA])
        .hand(P1, &[DISENCHANT])
        .mana(P1, ManaType::White, 2)
        .build();
    let agenda = s.find_on_battlefield(P0, &YAWGMOTHS_AGENDA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(agenda)],
        Payment::from_pool(),
    ));
    exiled(&s, &YAWGMOTHS_AGENDA);
    assert!(s.find_in_graveyard(P1, &DISENCHANT).is_some());
}

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn colours_activate(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    resolve_top(&activate(s, P0, source, i, targets, Payment::from_pool()).unwrap())
}

#[test]
fn goham_djinn_shrinks_while_its_color_is_most_common_or_tied() {
    let size = |own: usize, other: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[GOHAM_DJINN, FOREST])
            .battlefield(P1, &vec![SCATHE_ZOMBIES; own])
            .battlefield(P1, &vec![HILL_GIANT; other])
            .build();
        let djinn = colours_on(&s, P0, &GOHAM_DJINN);
        (s.power(djinn).unwrap(), s.toughness(djinn).unwrap())
    };
    assert_eq!(size(0, 0), (3, 3), "itself counts");
    assert_eq!(size(0, 1), (3, 3), "tied");
    assert_eq!(size(0, 2), (5, 5));
    assert_eq!(size(1, 2), (3, 3));
}

#[test]
fn tsabos_assassin_destroys_only_a_creature_of_a_most_common_color() {
    let s = Scenario::new()
        .battlefield(P0, &[TSABOS_ASSASSIN])
        .battlefield(P1, &[GOHAM_DJINN, HILL_GIANT, GRAY_OGRE, GRIZZLY_BEARS])
        .mana(P1, ManaType::Black, 2)
        .build();
    let assassin = colours_on(&s, P0, &TSABOS_ASSASSIN);
    let dies = |s: &GameState, card: &OracleId| {
        let target = colours_on(s, P1, card);
        colours_activate(s, assassin, "Destroy", vec![Target::Object(target)])
            .object(target)
            .is_none()
    };
    // Black and red are tied at two.
    assert!(dies(&s, &HILL_GIANT));
    assert!(!dies(&s, &GRIZZLY_BEARS));
    // It can't be regenerated.
    let djinn = colours_on(&s, P1, &GOHAM_DJINN);
    let i = ability_index(&s, djinn, "Regenerate");
    let shielded = act(&s, GameAction::pass(P0));
    let shielded =
        resolve_top(&activate(&shielded, P1, djinn, i, vec![], Payment::from_pool()).unwrap());
    assert!(dies(&shielded, &GOHAM_DJINN));
}

#[test]
fn spreading_plague_destroys_the_others_sharing_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SPREADING_PLAGUE, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[WHITE_KNIGHT, BLACK_KNIGHT, ORNITHOPTER])
        .hand(P0, &[WATCHWOLF, ORNITHOPTER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s1 = resolve_stack(&cast(&s, P0, &WATCHWOLF, vec![], Payment::from_pool()));
    for (p, card, left) in [
        (P0, WATCHWOLF, true),
        (P0, GRIZZLY_BEARS, false),
        (P0, HILL_GIANT, true),
        (P1, WHITE_KNIGHT, false),
        (P1, BLACK_KNIGHT, true),
        (P1, ORNITHOPTER, true),
    ] {
        assert_eq!(s1.find_on_battlefield(p, &card).is_some(), left, "{card}");
    }
    // Colorless creatures share no color.
    let s2 = resolve_stack(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    assert!(s2.find_on_battlefield(P1, &ORNITHOPTER).is_some());
}

#[test]
fn spreading_plague_uses_the_colors_of_a_creature_that_left() {
    let s = Scenario::new()
        .battlefield(P0, &[SPREADING_PLAGUE, HILL_GIANT])
        .hand(P0, &[GRAY_OGRE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &GRAY_OGRE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let ogre = colours_on(&s, P0, &GRAY_OGRE);
    assert_eq!(s.stack.len(), 1);
    let bolt = vec![Target::Object(ogre)];
    let s = resolve_stack(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

// ----- Do or Die -----

/// You separate the target player's creatures and they choose the pile
/// destroyed, regeneration or not (701.19c).
#[test]
fn do_or_die_destroys_the_pile_that_player_chooses() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}")
        .hand(P0, &[DO_OR_DIE])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[DRUDGE_SKELETONS, GRIZZLY_BEARS, HILL_GIANT, SWAMP])
        .build();
    let skeletons = choices_on(&s, P1, &DRUDGE_SKELETONS);
    let bears = choices_on(&s, P1, &GRIZZLY_BEARS);
    // A regeneration shield, first.
    let s = act(&s, GameAction::pass(P0));
    let swamp = choices_on(&s, P1, &SWAMP);
    let s = activate(&s, P1, skeletons, 0, vec![], Payment::tap(&[swamp])).unwrap();
    let s = resolve_top(&s);
    let s = choices_cast(&s, &DO_OR_DIE, vec![Target::Player(P1)]);
    let s = choose(&s, P0, vec![skeletons, bears]);
    let s = option(&s, P1, 0);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &DRUDGE_SKELETONS).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// "That card's mana value" is the one it had in the graveyard, not that of
/// what it entered as a copy of (Reanimate's ruling).
#[test]
fn phyrexian_delver_costs_the_mana_value_of_the_card_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[PHYREXIAN_DELVER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_DELVER,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    // It enters as a copy of Essence of the Wild, mana value 6.
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_OF_THE_WILD])
        .add_to(&s);
    let s = resolve_stack(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &ESSENCE_OF_THE_WILD).len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// The damage is the creature's power as it last existed, and goes to the
/// player who controlled it, not its owner (rule 608.2h).
#[test]
fn agonizing_demise_uses_the_power_and_controller_the_creature_had() {
    let s = pool_for(Scenario::new(), P0, "{2}{R}")
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[AGONIZING_DEMISE, GIANT_GROWTH, HARMLESS_OFFERING])
        .build();
    let giant = cards_03b_on(&s, P0, &HILL_GIANT);
    let s = give_away(&s, P0, giant);
    let s = pool_for(Scenario::new(), P0, "{G}").add_to(&s);
    let target = || vec![Target::Object(giant)];
    let s = resolve_top(&cast(&s, P0, &GIANT_GROWTH, target(), Payment::from_pool()));
    let s = pool_for(Scenario::new(), P0, "{4}{B}{R}").add_to(&s);
    let kicked = cards_03b_pay(true);
    let s = resolve_top(&cast(&s, P0, &AGONIZING_DEMISE, target(), kicked));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 14));
}

/// Ruling: activated in response to itself, it swaps any creature you have
/// for any of theirs.
#[test]
fn phyrexian_infiltrator_responds_to_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_INFILTRATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let me = cards_03b_on(&s, P0, &PHYREXIAN_INFILTRATOR);
    let bears = cards_03b_on(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_03b_on(&s, P1, &HILL_GIANT);
    let first = cards_04_use(&s, P0, me, "Exchange", vec![Target::Object(bears)]).unwrap();
    let both = cards_04_use(&first, P0, me, "Exchange", vec![Target::Object(giant)]).unwrap();
    let both = resolve_stack(&both);
    let controller = |id: ObjectId| both.object(id).unwrap().controller;
    assert_eq!(
        [controller(me), controller(bears), controller(giant)],
        [P0, P1, P0]
    );
    // Dead in response, it's not exchanged (701.12b).
    let s = cards_04_use(&s, P0, me, "Exchange", vec![Target::Object(giant)]).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let bolt = vec![Target::Object(me)];
    let s = resolve_stack(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
    assert_eq!(s.object(giant).unwrap().controller, P1);
    assert!(s.find_in_graveyard(P0, &PHYREXIAN_INFILTRATOR).is_some());
}

/// Rule 400.7: in the graveyard by then, it's a new object the ability
/// doesn't return.
#[test]
fn mourning_destroyed_in_response_stays_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MOURNING])
        .hand(P1, &[DISENCHANT])
        .mana(P0, ManaType::Black, 3)
        .mana(P1, ManaType::White, 2)
        .build();
    let giant = vec![Target::Object(cards_03b_on(&s, P1, &HILL_GIANT))];
    let s = resolve_top(&cast(&s, P0, &MOURNING, giant, Payment::from_pool()));
    let aura = cards_03b_on(&s, P0, &MOURNING);
    let s = cards_04_use(&s, P0, aura, "Return", vec![]).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let on_aura = vec![Target::Object(aura)];
    let s = resolve_stack(&cast(&s, P1, &DISENCHANT, on_aura, Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &MOURNING).is_some());
    assert!(s.find_in_hand(P0, &MOURNING).is_none());
}

/// Rule 305.7: only its land types and abilities are replaced.
#[test]
fn tainted_well_on_a_land_creature_keeps_its_creature_types() {
    let s = Scenario::new()
        .battlefield(P1, &[DRYAD_ARBOR])
        .hand(P0, &[TAINTED_WELL])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 3)
        .build();
    let arbor = cards_03b_on(&s, P1, &DRYAD_ARBOR);
    let on_arbor = vec![Target::Object(arbor)];
    let s = resolve_stack(&cast(&s, P0, &TAINTED_WELL, on_arbor, Payment::from_pool()));
    let c = s.characteristics(arbor).unwrap();
    let has = |t: &str| c.has_subtype(t);
    assert_eq!(
        (has("Swamp"), has("Forest"), has("Dryad")),
        (true, false, true)
    );
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(c.types.contains(&CardType::Creature));
}

/// Two creatures entering together each trigger, and each destroys the
/// other, one of them from the graveyard (608.2h).
#[test]
fn spreading_plague_destroys_both_creatures_that_enter_together() {
    let s = Scenario::new()
        .battlefield(P0, &[SPREADING_PLAGUE])
        .hand(P0, &[TWILIGHTS_CALL])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[ELVISH_VISIONARY, HILL_GIANT])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_stack(&cast(&s, P0, &TWILIGHTS_CALL, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &ELVISH_VISIONARY).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Ruling: the cards in your graveyard aren't in your hand (they can't be
/// discarded). A discarded, countered or dying card of yours is exiled; an
/// opponent's isn't, and they cast as many spells as they like.
#[test]
fn yawgmoths_agenda_leaves_the_graveyard_a_graveyard_and_the_opponent_alone() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[YAWGMOTHS_AGENDA, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .hand(P0, &[SHOCK])
        .hand(P1, &[MIND_ROT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let rot = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P1, &MIND_ROT, rot, Payment::from_pool()));
    assert!(s.pending.is_none());
    exiled(&s, &SHOCK);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let bears = vec![Target::Object(cards_03b_on(&s, P0, &GRIZZLY_BEARS))];
    let s = resolve_top(&cast(&s, P1, &LIGHTNING_BOLT, bears, Payment::from_pool()));
    exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Cards in the graveyard keep their own timing and costs: a creature only
/// in your main phase, one land a turn. A countered spell is exiled.
#[test]
fn yawgmoths_agenda_keeps_the_usual_timing() {
    let s = Scenario::new()
        .battlefield(P0, &[YAWGMOTHS_AGENDA])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let land = |s: &GameState, card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        let play = GameAction::play_land(P0, id).build();
        apply(s, play, &ApplyFlags::NONE)
    };
    let s = land(&s, &FOREST).unwrap();
    assert!(land(&s, &ISLAND).is_err());
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[YAWGMOTHS_AGENDA])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let theirs = act(&theirs, GameAction::pass(P1));
    let card = theirs.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&theirs, P0, card, vec![], Payment::from_pool()).is_err());
    let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    let spell = vec![Target::Object(spell_at(&s, 0))];
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &COUNTERSPELL, spell, Payment::from_pool()));
    exiled(&s, &GRIZZLY_BEARS);
}
