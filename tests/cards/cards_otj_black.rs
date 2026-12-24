//! Behaviour tests for the black Outlaws of Thunder Junction (OTJ) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn black(n: u32) -> Scenario {
    Scenario::new().mana(P0, ManaType::Black, n)
}

/// A 1/1 red Mercenary token (an outlaw).
fn mercenary() -> CardDefinition {
    mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap()
}

fn sacrificing(what: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(what)],
        ..Payment::from_pool()
    }
}

fn counters_of(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).unwrap().counter(&kind)
}

fn targets_rejected(s: &GameState, who: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: who,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Ambush Gigapede: "When this creature enters, target creature an
/// opponent controls gets -2/-2 until end of turn."
#[test]
fn ambush_gigapede_shrinks_an_opponents_creature() {
    let s = black(6)
        .hand(P0, &[AMBUSH_GIGAPEDE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AMBUSH_GIGAPEDE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(targets_rejected(&s, P0, vec![Target::Object(mine)]));
    let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "2/2 dies");
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &AMBUSH_GIGAPEDE).is_some());
}

/// Blacksnag Buzzard: "This creature enters with a +1/+1 counter on it if
/// a creature died this turn."
#[test]
fn blacksnag_buzzard_enters_with_a_counter_if_a_creature_died() {
    let run = |died: bool| {
        let s = black(3)
            .creature_died_this_turn(died)
            .hand(P0, &[BLACKSNAG_BUZZARD])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BLACKSNAG_BUZZARD,
            vec![],
            Payment::from_pool(),
        ));
        let id = s.find_on_battlefield(P0, &BLACKSNAG_BUZZARD).unwrap();
        (
            counters_of(&s, id, CounterKind::PlusOnePlusOne),
            s.power(id),
        )
    };
    assert_eq!(run(true), (1, Some(3)));
    assert_eq!(run(false), (0, Some(2)));
}

/// Boneyard Desecrator: "{1}{B}, Sacrifice another creature: Put a +1/+1
/// counter on this creature. If an outlaw was sacrificed this way, create a
/// Treasure token."
#[test]
fn boneyard_desecrator_makes_a_treasure_only_for_an_outlaw() {
    let run = |outlaw: bool| {
        let s = black(2)
            .battlefield(P0, &[BONEYARD_DESECRATOR])
            .battlefield(P0, &[BEAR_CUB]);
        let s = if outlaw {
            s.permanent(P0, mercenary())
        } else {
            s
        }
        .build();
        let desecrator = s.find_on_battlefield(P0, &BONEYARD_DESECRATOR).unwrap();
        let victim = if outlaw {
            s.find_on_battlefield_named(P0, "Mercenary Token").unwrap()
        } else {
            s.find_on_battlefield(P0, &BEAR_CUB).unwrap()
        };
        let i = ability_index(&s, desecrator, "Sacrifice another creature");
        assert!(
            activate(&s, P0, desecrator, i, vec![], sacrificing(desecrator)).is_err(),
            "another creature"
        );
        let s = resolve_top(&activate(&s, P0, desecrator, i, vec![], sacrificing(victim)).unwrap());
        (
            counters_of(&s, desecrator, CounterKind::PlusOnePlusOne),
            s.find_on_battlefield_named(P0, "Treasure Token").is_some(),
        )
    };
    assert_eq!(run(false), (1, false), "a Bear Cub isn't an outlaw");
    assert_eq!(run(true), (1, true), "a Mercenary token is");
}

/// Consuming Ashes: "Exile target creature. If it had mana value 3 or less,
/// surveil 2."
#[test]
fn consuming_ashes_exiles_and_surveils_for_a_cheap_creature() {
    let run = |target: OracleId| {
        let s = black(4)
            .hand(P0, &[CONSUMING_ASHES])
            .battlefield(P1, std::slice::from_ref(&target))
            .library(P0, &[FOREST, ISLAND, FOREST])
            .build();
        let creature = s.find_on_battlefield(P1, &target).unwrap();
        let s = cast(
            &s,
            P0,
            &CONSUMING_ASHES,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield(P1, &target).is_none(), "exiled");
        assert!(s.find_in_graveyard(P1, &target).is_none());
        s
    };
    let s = run(BEAR_CUB);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "mana value 2 surveils: {:?}",
        s.pending
    );
    let s = run(HILL_GIANT);
    assert!(s.pending.is_none(), "mana value 4 doesn't");
}

/// Corrupted Conviction: "As an additional cost to cast this spell,
/// sacrifice a creature. Draw two cards."
#[test]
fn corrupted_conviction_sacrifices_a_creature_to_draw_two() {
    let s = black(1)
        .hand(P0, &[CORRUPTED_CONVICTION])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(&s, P0, &CORRUPTED_CONVICTION, vec![], Payment::from_pool()).is_err(),
        "a creature must be sacrificed"
    );
    let s = cast(&s, P0, &CORRUPTED_CONVICTION, vec![], sacrificing(bear));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Neutralize the Guards: "Creatures target opponent controls get -1/-1
/// until end of turn. Surveil 2."
#[test]
fn neutralize_the_guards_shrinks_the_opponents_creatures() {
    let s = black(3)
        .hand(P0, &[NEUTRALIZE_THE_GUARDS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &NEUTRALIZE_THE_GUARDS,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "target opponent"
    );
    let s = cast(
        &s,
        P0,
        &NEUTRALIZE_THE_GUARDS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(cub), Some(1));
    assert_eq!(s.toughness(giant), Some(2));
    assert_eq!(s.power(mine), Some(2), "not my creatures");
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
}

/// Mourner's Surprise: "Return up to one target creature card from your
/// graveyard to your hand. Create a 1/1 red Mercenary creature token."
#[test]
fn mourners_surprise_returns_a_creature_and_makes_a_mercenary() {
    let s = black(2)
        .hand(P0, &[MOURNERS_SURPRISE])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MOURNERS_SURPRISE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature card"
    );
    let with = resolve_top(&cast(
        &s,
        P0,
        &MOURNERS_SURPRISE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(with.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(
        with.find_on_battlefield_named(P0, "Mercenary Token")
            .is_some()
    );
    // "Up to one": no target still makes the token.
    let without = resolve_top(&cast(
        &s,
        P0,
        &MOURNERS_SURPRISE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(without.find_in_hand(P0, &BEAR_CUB).is_none());
    assert!(
        without
            .find_on_battlefield_named(P0, "Mercenary Token")
            .is_some()
    );
}

/// Nezumi Linkbreaker: "When this creature dies, create a 1/1 red Mercenary
/// creature token ..."
#[test]
fn nezumi_linkbreaker_leaves_a_mercenary() {
    let s = Scenario::new()
        .battlefield(P0, &[NEZUMI_LINKBREAKER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rat = s.find_on_battlefield(P0, &NEZUMI_LINKBREAKER).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(rat)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &NEZUMI_LINKBREAKER).is_none());
    let s = resolve_top(&s);
    let merc = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    assert_eq!(s.power(merc), Some(1));
}

/// Rakish Crew: "When this enchantment enters, create a 1/1 red Mercenary
/// creature token ... Whenever an outlaw you control dies, each opponent
/// loses 1 life and you gain 1 life."
#[test]
fn rakish_crew_drains_when_an_outlaw_dies() {
    let s = black(3)
        .hand(P0, &[RAKISH_CREW, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &RAKISH_CREW, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Mercenary Token").is_some());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // A non-outlaw dies: nothing.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
    // The outlaw token dies: drain.
    let s = Scenario::new()
        .battlefield(P0, &[RAKISH_CREW])
        .permanent(P0, mercenary())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let merc2 = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(merc2)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Rictus Robber: "When this creature enters, if a creature died this turn,
/// create a 2/2 blue and black Zombie Rogue creature token."
#[test]
fn rictus_robber_makes_a_zombie_rogue_if_a_creature_died() {
    let run = |died: bool| {
        let s = black(4)
            .creature_died_this_turn(died)
            .hand(P0, &[RICTUS_ROBBER])
            .build();
        let s = resolve_top(&cast(&s, P0, &RICTUS_ROBBER, vec![], Payment::from_pool()));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        s.find_on_battlefield_named(P0, "Zombie Rogue Token")
            .map(|t| (s.power(t), s.toughness(t)))
    };
    assert_eq!(run(true), Some((Some(2), Some(2))));
    assert_eq!(run(false), None);
}

/// Rooftop Assassin: "When this creature enters, destroy target creature an
/// opponent controls that was dealt damage this turn."
#[test]
fn rooftop_assassin_destroys_a_damaged_creature() {
    let s = black(4)
        .hand(P0, &[ROOFTOP_ASSASSIN, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .build();
    let hurt = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let fresh = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(hurt)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOFTOP_ASSASSIN,
        vec![],
        Payment::from_pool(),
    ));
    // Neither an undamaged creature nor my own damaged one is a target.
    assert!(targets_rejected(&s, P0, vec![Target::Object(fresh)]));
    assert!(targets_rejected(&s, P0, vec![Target::Object(mine)]));
    let s = choose_targets(&s, P0, vec![Target::Object(hurt)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Shoot the Sheriff: "Destroy target non-outlaw creature."
#[test]
fn shoot_the_sheriff_destroys_only_a_non_outlaw() {
    let s = black(2)
        .hand(P0, &[SHOOT_THE_SHERIFF])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, mercenary())
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let merc = s.find_on_battlefield_named(P1, "Mercenary Token").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHOOT_THE_SHERIFF,
            vec![Target::Object(merc)],
            Payment::from_pool()
        )
        .is_err(),
        "an outlaw is protected"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOOT_THE_SHERIFF,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Skulduggery: "Until end of turn, target creature you control gets +1/+1
/// and target creature an opponent controls gets -1/-1."
#[test]
fn skulduggery_pumps_mine_and_shrinks_theirs() {
    let s = black(1)
        .hand(P0, &[SKULDUGGERY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SKULDUGGERY,
            vec![Target::Object(mine), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is an opponent's creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKULDUGGERY,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(1)));
}

/// Tinybones Joins Up: "When Tinybones Joins Up enters, any number of target
/// players each discard a card. Whenever a legendary creature you control
/// enters, any number of target players each mill a card and lose 1 life."
#[test]
fn tinybones_joins_up_discards_then_mills_for_a_legend() {
    let s = black(2)
        .hand(P0, &[TINYBONES_JOINS_UP, TINYBONES_THE_PICKPOCKET])
        .hand(P1, &[FOREST])
        .library(P1, &[ISLAND, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TINYBONES_JOINS_UP,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty(), "discarded");
    assert_eq!(s.player(P1).graveyard.len(), 1);
    // A legendary creature enters: mill and life loss.
    let s = resolve_top(&cast(
        &s,
        P0,
        &TINYBONES_THE_PICKPOCKET,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2, "milled a card");
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Tinybones, the Pickpocket: "Whenever Tinybones deals combat damage to a
/// player, you may cast target nonland permanent card from that player's
/// graveyard, and mana of any type can be spent to cast that spell."
#[test]
fn tinybones_the_pickpocket_casts_a_card_from_their_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[TINYBONES_THE_PICKPOCKET])
        .graveyard(P1, &[BEAR_CUB, FOREST, HILL_GIANT])
        .graveyard(P0, &[SHOCK, HILL_GIANT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .build();
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Mountain")
        .map(|o| o.id)
        .collect();
    let tinybones = s
        .find_on_battlefield(P0, &TINYBONES_THE_PICKPOCKET)
        .unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let mine = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    // P0 attacks and nobody blocks; the trigger asks for its target.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[tinybones], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(targets_rejected(&s, P0, vec![Target::Object(forest)]));
    assert!(targets_rejected(&s, P0, vec![Target::Object(mine)]));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    // Red mana pays for the green Bear Cub: mana of any type.
    let s = cast_from(&s, P0, cub, vec![], Payment::tap(&mountains)).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Desperate Bloodseeker: "Lifelink. When this creature enters, target
/// player mills two cards."
#[test]
fn desperate_bloodseeker_mills_a_target_player() {
    let run = |who: PlayerId| {
        let s = black(2)
            .hand(P0, &[DESPERATE_BLOODSEEKER])
            .library(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[ISLAND, ISLAND, ISLAND])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DESPERATE_BLOODSEEKER,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(who)]);
        let s = resolve_top(&s);
        (s.player(P0).graveyard.len(), s.player(P1).graveyard.len())
    };
    assert_eq!(run(P1), (0, 2));
    assert_eq!(run(P0), (2, 0));
}

/// Vault Plunderer: "When this creature enters, target player draws a card
/// and loses 1 life."
#[test]
fn vault_plunderer_makes_a_target_player_draw_and_lose_life() {
    let run = |who: PlayerId| {
        let s = black(3)
            .hand(P0, &[VAULT_PLUNDERER])
            .library(P0, &[FOREST, FOREST])
            .library(P1, &[ISLAND, ISLAND])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &VAULT_PLUNDERER,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(who)]);
        let s = resolve_top(&s);
        (
            s.player(P0).hand.len(),
            s.player(P1).hand.len(),
            s.player(P0).life,
            s.player(P1).life,
        )
    };
    assert_eq!(run(P1), (0, 1, 20, 19));
    assert_eq!(run(P0), (1, 0, 19, 20));
}

/// Treasure Dredger: "{1}, {T}, Pay 1 life: Create a Treasure token."
#[test]
fn treasure_dredger_pays_life_to_make_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[TREASURE_DREDGER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let dredger = s.find_on_battlefield(P0, &TREASURE_DREDGER).unwrap();
    let i = ability_index(&s, dredger, "Create a Treasure");
    let s = resolve_top(&activate(&s, P0, dredger, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert_eq!(s.player(P0).life, 19);
    assert!(s.object(dredger).unwrap().tapped);
    assert!(
        activate(&s, P0, dredger, i, vec![], Payment::from_pool()).is_err(),
        "it's tapped"
    );
}

/// Binding Negotiation: "Target opponent reveals their hand. You may choose a
/// nonland card from it. If you do, they discard it. Otherwise, you may put
/// a face-up exiled card they own into their graveyard."
#[test]
fn binding_negotiation_discards_a_nonland_card() {
    let s = black(2)
        .hand(P0, &[BINDING_NEGOTIATION])
        .hand(P1, &[BEAR_CUB, FOREST])
        .exile(P1, &[SHOCK])
        .build();
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BINDING_NEGOTIATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a nonland card"
    );
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    // "If you do": the exiled card is left alone.
    assert!(s.pending.is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Shock")
    );
}

#[test]
fn binding_negotiation_otherwise_puts_an_exiled_card_into_the_graveyard() {
    let position = || {
        black(2)
            .hand(P0, &[BINDING_NEGOTIATION])
            .hand(P1, &[BEAR_CUB])
            .exile(P1, &[SHOCK])
            .exile(P0, &[LIGHTNING_BOLT])
            .build()
    };
    let s = position();
    let shock = exiled(&s, &SHOCK);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BINDING_NEGOTIATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Choosing no card from the hand takes the "otherwise" branch.
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some(), "nothing discarded");
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a card they own"
    );
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Caustic Bronco: "Whenever this creature attacks, reveal the top card of
/// your library and put it into your hand. You lose life equal to that card's
/// mana value if this creature isn't saddled. Otherwise, each opponent loses
/// that much life."
#[test]
fn caustic_bronco_costs_you_life_unless_saddled() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[CAUSTIC_BRONCO, HILL_GIANT])
            .library(P0, &[BEAR_CUB, FOREST])
            .build()
    };
    // Not saddled: I lose life equal to the card's mana value (2).
    let s = position();
    let bronco = s.find_on_battlefield(P0, &CAUSTIC_BRONCO).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[bronco], P1));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 20));
    // Saddled (tapping Hill Giant, power 3): each opponent loses that much.
    let s = position();
    let bronco = s.find_on_battlefield(P0, &CAUSTIC_BRONCO).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, bronco, "Saddle");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bronco,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![giant])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.object(bronco).unwrap().saddled);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[bronco], P1));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// Desert's Due: "Target creature gets -2/-2 until end of turn. It gets an
/// additional -1/-1 until end of turn for each Desert you control."
#[test]
fn deserts_due_shrinks_more_for_each_desert_you_control() {
    let run = |mine: usize, theirs: usize| {
        let s = black(2)
            .hand(P0, &[DESERTS_DUE])
            .battlefield(P0, &vec![ABRADED_BLUFFS; mine])
            .battlefield(P1, &vec![ABRADED_BLUFFS; theirs])
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let giant = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DESERTS_DUE,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        s.power(giant)
    };
    assert_eq!(run(0, 0), Some(2), "-2/-2 on a 4/4");
    assert_eq!(run(1, 0), Some(1), "one Desert");
    assert_eq!(run(2, 0), None, "two Deserts: -4/-4 kills a 4/4");
    assert_eq!(run(0, 2), Some(2), "only my Deserts count");
}

/// Hollow Marauder: "This spell costs {1} less to cast for each creature
/// card in your graveyard. Flying. When this creature enters, any number of
/// target opponents each discard a card. For each of those opponents who
/// didn't discard a card with mana value 4 or greater, draw a card."
#[test]
fn hollow_marauder_costs_less_and_draws_unless_a_big_card_is_discarded() {
    // Four creature cards in the graveyard: {6}{B} costs {2}{B}.
    let s = black(3)
        .hand(P0, &[HOLLOW_MARAUDER])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, FOREST])
        .build();
    assert!(
        try_cast(&s, P0, &HOLLOW_MARAUDER, vec![], Payment::from_pool()).is_ok(),
        "{{2}}{{B}} with four creature cards in the graveyard"
    );
    let s = black(3).hand(P0, &[HOLLOW_MARAUDER]).build();
    assert!(
        try_cast(&s, P0, &HOLLOW_MARAUDER, vec![], Payment::from_pool()).is_err(),
        "full price without them"
    );
    let run = |discard: &[OracleId]| {
        let s = black(7)
            .hand(P0, &[HOLLOW_MARAUDER])
            .library(P0, &[FOREST, FOREST])
            .hand(P1, discard)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &HOLLOW_MARAUDER,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        let s = resolve_top(&s);
        assert!(s.player(P1).hand.is_empty(), "discarded");
        s.player(P0).hand.len()
    };
    assert_eq!(run(&[BEAR_CUB]), 1, "mana value 2: draw");
    assert_eq!(run(&[HILL_GIANT]), 0, "mana value 4: no draw");
    assert_eq!(run(&[]), 1, "no card discarded: draw");
    // No targets at all: no discard and no draw.
    let s = black(7)
        .hand(P0, &[HOLLOW_MARAUDER])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOLLOW_MARAUDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Pitiless Carnage: "Sacrifice any number of permanents you control, then
/// draw that many cards."
#[test]
fn pitiless_carnage_draws_a_card_for_each_sacrifice() {
    let s = black(4)
        .hand(P0, &[PITILESS_CARNAGE])
        .battlefield(P0, &[BEAR_CUB, FOREST, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PITILESS_CARNAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![theirs]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "permanents you control"
    );
    let s = choose(&s, P0, vec![cub, forest]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).hand.len(), 2, "two cards drawn");
}

/// Unscrupulous Contractor: "When this creature enters, you may sacrifice a
/// creature. When you do, target player draws two cards and loses 2 life."
#[test]
fn unscrupulous_contractor_sacrifices_for_a_card_draw_and_life_loss() {
    let position = || {
        black(3)
            .hand(P0, &[UNSCRUPULOUS_CONTRACTOR])
            .battlefield(P0, &[BEAR_CUB])
            .library(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[ISLAND, ISLAND, ISLAND])
            .build()
    };
    let s = position();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSCRUPULOUS_CONTRACTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
    // Declining the sacrifice does nothing.
    let s = position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSCRUPULOUS_CONTRACTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Blacksnag Buzzard: "Plot {1}{B}": plotted for {1}{B}, then cast for free on
/// a later turn.
#[test]
fn blacksnag_buzzard_can_be_plotted_and_cast_on_a_later_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP])
        .hand(P0, &[BLACKSNAG_BUZZARD])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let card = s.find_in_hand(P0, &BLACKSNAG_BUZZARD).unwrap();
    let plotted = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::tap(&swamps))
            .build(),
    );
    let exiled = *plotted.exile.last().unwrap();
    let free = || Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    assert!(
        cast_from(&plotted, P0, exiled, vec![], free()).is_err(),
        "not the turn it was plotted"
    );
    let mut g = Game { s: plotted };
    g.advance_to(3, Step::PrecombatMain);
    g.act(GameAction::cast(P0, exiled).payment(free()).build());
    g.resolve_top();
    assert!(g.s.find_on_battlefield(P0, &BLACKSNAG_BUZZARD).is_some());
}

/// Forsaken Miner: "Whenever you commit a crime, you may pay {B}. If you
/// do, return this card from your graveyard to the battlefield." It
/// triggers from the graveyard.
#[test]
fn forsaken_miner_returns_from_the_graveyard_after_a_crime() {
    let s = Scenario::new()
        .graveyard(P0, &[FORSAKEN_MINER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the bolt and the Miner's trigger");
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &FORSAKEN_MINER).is_some());
    assert!(s.find_in_graveyard(P0, &FORSAKEN_MINER).is_none());
}

/// Forsaken Miner: declining to pay leaves it in the graveyard; on the
/// battlefield, it can't block.
#[test]
fn forsaken_miner_stays_unless_paid_and_cant_block() {
    let s = Scenario::new()
        .graveyard(P0, &[FORSAKEN_MINER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.find_in_graveyard(P0, &FORSAKEN_MINER).is_some());

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[FORSAKEN_MINER])
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let miner = s.find_on_battlefield(P0, &FORSAKEN_MINER).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let err = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: miner,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(err.is_err(), "it can't block");
}

/// Overzealous Muscle: "Whenever you commit a crime during your turn, this
/// creature gains indestructible until end of turn." Not on an opponent's
/// turn.
#[test]
fn overzealous_muscle_gains_indestructible_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERZEALOUS_MUSCLE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let muscle = s.find_on_battlefield(P0, &OVERZEALOUS_MUSCLE).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.has_keyword(muscle, Keyword::Indestructible));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OVERZEALOUS_MUSCLE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "not during your turn");
}

/// Casts Lightning Bolt at `target` with mana from the pool.
fn bolt_at(s: &GameState, target: Target) -> GameState {
    cast(s, P0, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
}

/// A crime scenario: P0 has the cards, Lightning Bolts and the mana.
fn crime(battlefield: &[OracleId], bolts: usize) -> Scenario {
    Scenario::new()
        .battlefield(P0, battlefield)
        .hand(P0, &vec![LIGHTNING_BOLT; bolts])
        .mana(P0, ManaType::Red, bolts as u32)
        .library(P0, &[FOREST, FOREST, FOREST])
}

/// Blood Hustler: "Whenever you commit a crime, put a +1/+1 counter on this
/// creature. This ability triggers only once each turn. {3}{B}: Target
/// opponent loses 1 life and you gain 1 life."
#[test]
fn blood_hustler_grows_once_each_turn_when_you_commit_a_crime() {
    let s = crime(&[BLOOD_HUSTLER], 2).build();
    let hustler = s.find_on_battlefield(P0, &BLOOD_HUSTLER).unwrap();
    // Two crimes in a turn: one counter.
    let s = bolt_at(&s, Target::Player(P1));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(counters_of(&s, hustler, CounterKind::PlusOnePlusOne), 1);
    let s = resolve_top(&bolt_at(&s, Target::Player(P1)));
    assert_eq!(s.stack.len(), 0);
    assert_eq!(counters_of(&s, hustler, CounterKind::PlusOnePlusOne), 1);
    // Targeting yourself isn't a crime.
    let s = crime(&[BLOOD_HUSTLER], 1).build();
    let s = bolt_at(&s, Target::Player(P0));
    assert_eq!(s.stack.len(), 1, "no trigger");
}

#[test]
fn blood_hustler_drains_for_four_mana() {
    let s = black(4).battlefield(P0, &[BLOOD_HUSTLER]).build();
    let hustler = s.find_on_battlefield(P0, &BLOOD_HUSTLER).unwrap();
    let i = ability_index(&s, hustler, "loses 1 life");
    assert!(
        activate(
            &s,
            P0,
            hustler,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "target opponent"
    );
    let s = activate(
        &s,
        P0,
        hustler,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    // Targeting an opponent is a crime: the Hustler's own trigger is above it.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Gisa, the Hellraiser: "Ward—{2}, Pay 2 life. Skeletons and Zombies you
/// control get +1/+1 and have menace. Whenever you commit a crime, create two
/// tapped 2/2 blue and black Zombie Rogue creature tokens. This ability
/// triggers only once each turn."
#[test]
fn gisa_makes_zombies_on_a_crime_and_buffs_skeletons_and_zombies() {
    let s = crime(&[GISA_THE_HELLRAISER, FORSAKEN_MINER, BEAR_CUB], 2)
        .battlefield(P1, &[FORSAKEN_MINER])
        .build();
    let gisa = s.find_on_battlefield(P0, &GISA_THE_HELLRAISER).unwrap();
    let miner = s.find_on_battlefield(P0, &FORSAKEN_MINER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &FORSAKEN_MINER).unwrap();
    assert_eq!((s.power(miner), s.toughness(miner)), (Some(3), Some(3)));
    assert!(s.has_keyword(miner, Keyword::Menace));
    assert_eq!(s.power(gisa), Some(4), "a Human Warlock");
    assert_eq!(s.power(cub), Some(2));
    assert_eq!(s.power(theirs), Some(2), "only yours");
    let s = resolve_top(&bolt_at(&s, Target::Player(P1)));
    let s = resolve_top(&s);
    let zombies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Zombie Rogue Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(zombies.len(), 2);
    for z in zombies {
        assert!(s.object(z).unwrap().tapped);
        assert_eq!(
            (s.power(z), s.toughness(z)),
            (Some(3), Some(3)),
            "Zombies too"
        );
        assert!(s.has_keyword(z, Keyword::Menace));
    }
    // Only once each turn.
    let s = bolt_at(&s, Target::Player(P1));
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn gisa_has_ward_two_and_two_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GISA_THE_HELLRAISER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let gisa = s.find_on_battlefield(P0, &GISA_THE_HELLRAISER).unwrap();
    let cast_bolt = |s: &GameState| {
        cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(gisa)],
            Payment::from_pool(),
        )
    };
    // Pay the ward cost: the spell stays.
    let s1 = resolve_top(&cast_bolt(&s));
    let s1 = pay(&s1, P1, Some(Payment::from_pool()));
    assert_eq!(s1.player(P1).life, 18, "paid 2 life");
    assert_eq!(s1.stack.len(), 1, "the Bolt isn't countered");
    // Decline: it's countered.
    let s2 = resolve_top(&cast_bolt(&s));
    let s2 = pay(&s2, P1, None);
    assert!(s2.stack.is_empty());
    assert!(s2.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s2.player(P1).life, 20);
}

/// Kaervek, the Punisher: "Whenever you commit a crime, exile up to one
/// target black card from your graveyard and copy it. You may cast the copy.
/// If you do, you lose 2 life."
#[test]
fn kaervek_casts_a_copy_of_a_black_card_and_costs_two_life() {
    let position = || {
        crime(&[KAERVEK_THE_PUNISHER], 1)
            .graveyard(P0, &[VAULT_PLUNDERER, BEAR_CUB])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = position();
    let plunderer = s.find_in_graveyard(P0, &VAULT_PLUNDERER).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = bolt_at(&s, Target::Player(P1));
    assert!(
        targets_rejected(&s, P0, vec![Target::Object(cub)]),
        "a black card"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(plunderer)]);
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P0, &VAULT_PLUNDERER).is_none(),
        "exiled"
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the copy to be offered, got {:?}", s.pending);
    };
    let s = cast_from(&s, P0, copy, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).life, 18, "lost 2 life");
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Vault Plunderer").is_some(),
        "a copy of a permanent spell becomes a token"
    );
    // Declining the cast: no life lost.
    let s = position();
    let plunderer = s.find_in_graveyard(P0, &VAULT_PLUNDERER).unwrap();
    let s = bolt_at(&s, Target::Player(P1));
    let s = choose_targets(&s, P0, vec![Target::Object(plunderer)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield_named(P0, "Vault Plunderer").is_none());
}

/// Rattleback Apothecary: "Deathtouch. Whenever you commit a crime, target
/// creature you control gains your choice of menace or lifelink until end of
/// turn."
#[test]
fn rattleback_apothecary_grants_menace_or_lifelink_on_a_crime() {
    let run = |choice: usize| {
        let s = crime(&[RATTLEBACK_APOTHECARY, BEAR_CUB], 1).build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = bolt_at(&s, Target::Player(P1));
        let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, choice);
        (
            s.has_keyword(cub, Keyword::Menace),
            s.has_keyword(cub, Keyword::Lifelink),
        )
    };
    assert_eq!(run(0), (true, false));
    assert_eq!(run(1), (false, true));
}

/// Raven of Fell Omens: "Flying. Whenever you commit a crime, each opponent
/// loses 1 life and you gain 1 life. This ability triggers only once each
/// turn."
#[test]
fn raven_of_fell_omens_drains_once_each_turn() {
    let s = crime(&[RAVEN_OF_FELL_OMENS], 2).build();
    let s = resolve_top(&resolve_top(&bolt_at(&s, Target::Player(P1))));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 16));
    let s = resolve_top(&bolt_at(&s, Target::Player(P1)));
    assert_eq!(
        (s.player(P0).life, s.player(P1).life),
        (21, 13),
        "no second drain"
    );
}

/// Servant of the Stinger: "Deathtouch. Whenever this creature deals combat
/// damage to a player, if you've committed a crime this turn, you may
/// sacrifice this creature. If you do, search your library for a card, put
/// it into your hand, then shuffle."
#[test]
fn servant_of_the_stinger_tutors_after_a_crime() {
    let position = |bolts: usize| {
        crime(&[SERVANT_OF_THE_STINGER], bolts)
            .library(P0, &[HILL_GIANT])
            .build()
    };
    // After a crime: the trigger, sacrificing, and the search.
    let s = position(1);
    let servant = s.find_on_battlefield(P0, &SERVANT_OF_THE_STINGER).unwrap();
    let s = resolve_top(&bolt_at(&s, Target::Player(P1)));
    let s = hit_unblocked(&s, servant);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![servant]);
    assert!(s.find_in_graveyard(P0, &SERVANT_OF_THE_STINGER).is_some());
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    // Declining the sacrifice: nothing is searched.
    let s = position(1);
    let s = resolve_top(&bolt_at(&s, Target::Player(P1)));
    let s = hit_unblocked(&s, servant);
    let s = choose(&resolve_top(&s), P0, vec![]);
    assert!(s.find_on_battlefield(P0, &SERVANT_OF_THE_STINGER).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_none());
    // Without a crime this turn: no trigger (intervening "if").
    let s = position(0);
    let s = hit_unblocked(&s, servant);
    assert!(s.stack.is_empty());
}

/// Vadmir, New Blood: "Whenever you commit a crime, put a +1/+1 counter on
/// Vadmir. This ability triggers only once each turn. As long as Vadmir has
/// four or more +1/+1 counters on it, it has menace and lifelink."
#[test]
fn vadmir_gains_counters_and_then_menace_and_lifelink() {
    let s = crime(&[VADMIR_NEW_BLOOD], 2).build();
    let vadmir = s.find_on_battlefield(P0, &VADMIR_NEW_BLOOD).unwrap();
    let s = resolve_top(&resolve_top(&bolt_at(&s, Target::Player(P1))));
    assert_eq!(counters_of(&s, vadmir, CounterKind::PlusOnePlusOne), 1);
    let s = resolve_top(&bolt_at(&s, Target::Player(P1)));
    assert_eq!(
        counters_of(&s, vadmir, CounterKind::PlusOnePlusOne),
        1,
        "once"
    );
    let with = |n: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[VADMIR_NEW_BLOOD])
            .counters(P0, &VADMIR_NEW_BLOOD, CounterKind::PlusOnePlusOne, n)
            .build();
        let v = s.find_on_battlefield(P0, &VADMIR_NEW_BLOOD).unwrap();
        (
            s.has_keyword(v, Keyword::Menace),
            s.has_keyword(v, Keyword::Lifelink),
        )
    };
    assert_eq!(with(3), (false, false));
    assert_eq!(with(4), (true, true));
}

/// Casts a spree spell from P0's hand with the chosen modes (indices) and
/// the targets of those modes in order, paying from the pool.
fn spree_cast(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Insatiable Avarice: "+ {2} — Search your library for a card, then
/// shuffle and put that card on top. + {B}{B} — Target player draws three
/// cards and loses 3 life." Both: {B} + {2} + {B}{B}.
#[test]
fn insatiable_avarice_tutors_to_the_top_and_drains_a_player() {
    let s = Scenario::new()
        .hand(P0, &[INSATIABLE_AVARICE])
        .mana(P0, ManaType::Black, 5)
        .library(P0, &[FOREST, ISLAND, SWAMP, SERRA_ANGEL])
        .library(P1, &[FOREST; 5])
        .build();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = spree_cast(
        &s,
        &INSATIABLE_AVARICE,
        vec![0, 1],
        vec![Target::Player(P1)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![angel]);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&SERRA_ANGEL),
        "on top of the library"
    );
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).life, 17);
}

/// Insatiable Avarice's second mode alone can target yourself.
#[test]
fn insatiable_avarice_second_mode_alone() {
    let s = Scenario::new()
        .hand(P0, &[INSATIABLE_AVARICE])
        .mana(P0, ManaType::Black, 3)
        .library(P0, &[FOREST; 5])
        .build();
    let s = resolve_top(&spree_cast(
        &s,
        &INSATIABLE_AVARICE,
        vec![1],
        vec![Target::Player(P0)],
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).life, 17);
}

/// Lively Dirge: "+ {1} — Search your library for a card, put it into your
/// graveyard, then shuffle. + {2} — Return up to two creature cards with
/// total mana value 4 or less from your graveyard to the battlefield."
/// Both: {1}{B} + {1} + {2}.
#[test]
fn lively_dirge_searches_to_the_graveyard_and_reanimates_cheap_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LIVELY_DIRGE])
        .mana(P0, ManaType::Black, 5)
        .library(P0, &[FOREST, ISLAND])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, SERRA_ANGEL])
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = spree_cast(&s, &LIVELY_DIRGE, vec![0, 1], vec![]);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // Total mana value 4 or less: the angel (5) isn't allowed, bears (2)
    // and lions (1) are.
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears, lions]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Rush of Dread: "+ {1} — Target opponent sacrifices half the creatures
/// they control of their choice, rounded up. + {2} — … discards half the
/// cards in their hand, rounded up. + {2} — … loses half their life,
/// rounded up." All three: {1}{B}{B} + {1} + {2} + {2}.
#[test]
fn rush_of_dread_takes_half_of_everything_rounded_up() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P1, &[FOREST; 5])
        .hand(P0, &[RUSH_OF_DREAD])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = spree_cast(
        &s,
        &RUSH_OF_DREAD,
        vec![0, 1, 2],
        vec![Target::Player(P1), Target::Player(P1), Target::Player(P1)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    // Three creatures: two are sacrificed, their choice.
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = choose(&s, P1, vec![lions, bears[0]]);
    assert_eq!(s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).len(), 1);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    // Five cards: three are discarded.
    let hand: Vec<ObjectId> = s.player(P1).hand.iter().take(3).copied().collect();
    let s = choose(&s, P1, hand);
    assert_eq!(s.player(P1).hand.len(), 2);
    // 20 life: half is 10.
    assert_eq!(s.player(P1).life, 10);
}

/// Rush of Dread's life loss rounds up: 15 life becomes 7.
#[test]
fn rush_of_dread_life_loss_rounds_up() {
    let s = Scenario::new()
        .life(P1, 15)
        .hand(P0, &[RUSH_OF_DREAD])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&spree_cast(
        &s,
        &RUSH_OF_DREAD,
        vec![2],
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 7);
}

/// Rush of Dread only targets an opponent.
#[test]
fn rush_of_dread_refuses_yourself() {
    let s = Scenario::new()
        .hand(P0, &[RUSH_OF_DREAD])
        .mana(P0, ManaType::Black, 5)
        .build();
    let id = s.find_in_hand(P0, &RUSH_OF_DREAD).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, id)
                .modes(vec![2])
                .targets(vec![Target::Player(P0)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// Unfortunate Accident: "+ {2}{B} — Destroy target creature. + {1} — Create
/// a 1/1 red Mercenary creature token…" Both: {B} + {2}{B} + {1}.
#[test]
fn unfortunate_accident_destroys_and_makes_a_mercenary() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[UNFORTUNATE_ACCIDENT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = spree_cast(
        &s,
        &UNFORTUNATE_ACCIDENT,
        vec![0, 1],
        vec![Target::Object(bears)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let merc = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    assert_eq!((s.power(merc), s.toughness(merc)), (Some(1), Some(1)));
}

/// Unfortunate Accident's token mode alone costs {B} + {1}.
#[test]
fn unfortunate_accident_token_mode_alone() {
    let s = Scenario::new()
        .hand(P0, &[UNFORTUNATE_ACCIDENT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&spree_cast(&s, &UNFORTUNATE_ACCIDENT, vec![1], vec![]));
    assert!(s.find_on_battlefield_named(P0, "Mercenary Token").is_some());
}
