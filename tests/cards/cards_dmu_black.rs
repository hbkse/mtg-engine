//! Behaviour tests for the black Dominaria United (DMU) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Casts the read-ahead Saga `saga` from P0's hand (paying from the pool),
/// lets it resolve and chooses `chapter` as it enters (rule 702.155b).
fn black_read_ahead(s: &GameState, saga: &OracleId, chapter: usize) -> GameState {
    let s = resolve_top(&cast(s, P0, saga, vec![], Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Number {
                    min: 1,
                    max: Some(3),
                },
                ..
            })
        ),
        "read ahead asks for the chapter: {:?}",
        s.pending
    );
    option(&s, P0, chapter)
}

/// Braids's Frightful Return I: "You may sacrifice a creature. If you do,
/// each opponent discards a card." Declining, nobody discards.
#[test]
fn braidss_frightful_return_chapter_one_sacrifices_for_a_discard() {
    let setup = || {
        let s = Scenario::new()
            .hand(P0, &[BRAIDSS_FRIGHTFUL_RETURN])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Black, 3)
            .build();
        resolve_top(&black_read_ahead(&s, &BRAIDSS_FRIGHTFUL_RETURN, 1))
    };
    let s = setup();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "discarded");

    let s = choose(&setup(), P0, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// Braids's Frightful Return II: "Return target creature card from your
/// graveyard to your hand."
#[test]
fn braidss_frightful_return_chapter_two_returns_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[BRAIDSS_FRIGHTFUL_RETURN])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = black_read_ahead(&s, &BRAIDSS_FRIGHTFUL_RETURN, 2);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Braids's Frightful Return III: "Target opponent may sacrifice a nonland,
/// nontoken permanent of their choice. If they don't, they lose 2 life and
/// you draw a card."
#[test]
fn braidss_frightful_return_chapter_three_sacrifice_or_lose_life() {
    let setup = || {
        let s = Scenario::new()
            .hand(P0, &[BRAIDSS_FRIGHTFUL_RETURN])
            .battlefield(P1, &[BEAR_CUB, FOREST])
            .mana(P0, ManaType::Black, 3)
            .unknown_library(P0, 3)
            .build();
        let s = black_read_ahead(&s, &BRAIDSS_FRIGHTFUL_RETURN, 3);
        resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]))
    };
    let s = setup();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land can't be sacrificed this way"
    );
    let s = choose(&s, P1, vec![cub]);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).hand.len(), 0);

    let s = choose(&setup(), P1, vec![]);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), 1, "you draw a card");
}

/// The Cruelty of Gix I: "Target opponent reveals their hand. You choose a
/// creature or planeswalker card from it. That player discards that card."
#[test]
fn the_cruelty_of_gix_chapter_one_takes_a_creature_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[THE_CRUELTY_OF_GIX])
        .hand(P1, &[SERRA_ANGEL, LIGHTNING_BOLT, LILIANA_VESS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = black_read_ahead(&s, &THE_CRUELTY_OF_GIX, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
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
        "not a creature or planeswalker"
    );
    let vess = s.find_in_hand(P1, &LILIANA_VESS).unwrap();
    let s = choose(&s, P0, vec![vess]);
    assert!(s.find_in_graveyard(P1, &LILIANA_VESS).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// The Cruelty of Gix II: "Search your library for a card, put that card
/// into your hand, then shuffle. You lose 3 life."
#[test]
fn the_cruelty_of_gix_chapter_two_tutors_for_three_life() {
    let s = Scenario::new()
        .hand(P0, &[THE_CRUELTY_OF_GIX])
        .library(P0, &[FOREST, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&black_read_ahead(&s, &THE_CRUELTY_OF_GIX, 2));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 17);
}

/// The Cruelty of Gix III: "Put target creature card from a graveyard onto
/// the battlefield under your control." (An opponent's graveyard too.)
#[test]
fn the_cruelty_of_gix_chapter_three_reanimates_from_any_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[THE_CRUELTY_OF_GIX])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = black_read_ahead(&s, &THE_CRUELTY_OF_GIX, 3);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let on_battlefield = s
        .permanents()
        .find(|o| o.card.name == "Serra Angel")
        .expect("returned");
    assert_eq!(on_battlefield.controller, P0);
    assert_eq!(on_battlefield.owner, P1);
}

/// Defiler of Flesh: "As an additional cost to cast black permanent
/// spells, you may pay 2 life. Those spells cost {B} less ... Whenever you
/// cast a black permanent spell, target creature you control gets +1/+1
/// and gains menace until end of turn."
#[test]
fn defiler_of_flesh_pays_life_for_black_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILER_OF_FLESH, GRIZZLY_BEARS])
        .hand(P0, &[STRONGHOLD_ARENA])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let defiler = s.find_on_battlefield(P0, &DEFILER_OF_FLESH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &STRONGHOLD_ARENA,
        vec![],
        Payment {
            additional: vec![AdditionalCost::LifeForReduction(defiler)],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Menace));
}

/// Liliana of the Veil: "+1: Each player discards a card. −2: Target
/// player sacrifices a creature. −6: Separate all permanents target player
/// controls into two piles. That player sacrifices all permanents in the
/// pile of their choice."
#[test]
fn liliana_of_the_veil_discards_edicts_and_splits_piles() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_OF_THE_VEIL])
        .hand(P0, &[FOREST])
        .hand(P1, &[ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_OF_THE_VEIL).unwrap();
    let plus = resolve_top(&activate(&s, P0, lili, 0, vec![], Payment::from_pool()).unwrap());
    assert!(plus.player(P0).hand.is_empty());
    assert!(plus.player(P1).hand.is_empty());
    assert_eq!(plus.object(lili).unwrap().counter(&CounterKind::Loyalty), 4);
    let edict = resolve_top(
        &activate(
            &s,
            P0,
            lili,
            1,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(edict.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_OF_THE_VEIL])
        .counters(P0, &LILIANA_OF_THE_VEIL, CounterKind::Loyalty, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ISLAND])
        .build();
    let lili = s.find_on_battlefield(P0, &LILIANA_OF_THE_VEIL).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lili,
            2,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![giant, island]);
    // P1 picks the Bears alone.
    let s = option(&s, P1, 1);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

/// Stronghold Arena: "Kicker {G} and/or {W}. When this enchantment enters,
/// you gain 3 life for each time it was kicked. Whenever one or more
/// creatures you control deal combat damage to a player, you may reveal the
/// top card of your library and put it into your hand. If you do, you lose
/// life equal to its mana value."
#[test]
fn stronghold_arena_gains_per_kick_and_draws_for_damage() {
    let s = Scenario::new()
        .hand(P0, &[STRONGHOLD_ARENA])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &STRONGHOLD_ARENA,
        vec![],
        Payment {
            additional: vec![AdditionalCost::KickerAt(0), AdditionalCost::KickerAt(1)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 26, "3 life for each of two kicks");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STRONGHOLD_ARENA, GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 16, "the Giant's mana value");
    assert_eq!(s.player(P1).life, 18);
}

fn kick_pool(indexes: &[usize]) -> Payment {
    Payment {
        additional: indexes
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves everything on the stack (no decisions expected).
fn settle_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Aggressive Sabotage: "Kicker {R}. Target player discards two cards. If
/// this spell was kicked, it deals 3 damage to that player."
#[test]
fn aggressive_sabotage_discards_two_and_burns_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[AGGRESSIVE_SABOTAGE])
        .hand(P1, &[SERRA_ANGEL, LIGHTNING_BOLT, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &AGGRESSIVE_SABOTAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let a = plain.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let b = plain.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let plain = choose(&plain, P1, vec![a, b]);
    assert_eq!(plain.player(P1).hand.len(), 1);
    assert_eq!(plain.player(P1).life, 20);

    let kicked = resolve_top(&cast(
        &s,
        P0,
        &AGGRESSIVE_SABOTAGE,
        vec![Target::Player(P1)],
        kick_pool(&[0]),
    ));
    let a = kicked.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let b = kicked.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let kicked = choose(&kicked, P1, vec![a, b]);
    assert_eq!(kicked.player(P1).hand.len(), 1);
    assert_eq!(kicked.player(P1).life, 17);
}

/// Balduvian Atrocity: "When this creature enters, if it was kicked, return
/// target creature card with mana value 3 or less from your graveyard to the
/// battlefield. It gains haste. Sacrifice it at the beginning of the next
/// end step."
#[test]
fn balduvian_atrocity_reanimates_a_cheap_creature_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[BALDUVIAN_ATROCITY])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();

    // Unkicked: no trigger.
    let plain = resolve_top(&cast(
        &s,
        P0,
        &BALDUVIAN_ATROCITY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty());
    assert!(plain.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let k = resolve_top(&cast(&s, P0, &BALDUVIAN_ATROCITY, vec![], kick_pool(&[0])));
    assert!(matches!(k.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &k,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 4"
    );
    let k = resolve_top(&choose_targets(&k, P0, vec![Target::Object(bears)]));
    let back = on_bf(&k, P0, &GRIZZLY_BEARS);
    assert!(k.has_keyword(back, Keyword::Haste));
    // Sacrificed at the beginning of the next end step.
    let k = advance_until(&k, |s| s.turn.step == Step::End && s.priority.is_some());
    let k = settle_all(&k);
    assert!(k.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(k.find_on_battlefield(P0, &BALDUVIAN_ATROCITY).is_some());
}

/// Battle-Rage Blessing: "Target creature gains deathtouch and indestructible
/// until end of turn."
#[test]
fn battle_rage_blessing_grants_deathtouch_and_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_RAGE_BLESSING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &BATTLE_RAGE_BLESSING,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BATTLE_RAGE_BLESSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Battlefly Swarm: "{B}: This creature gains deathtouch until end of turn."
#[test]
fn battlefly_swarm_gains_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLEFLY_SWARM])
        .mana(P0, ManaType::Black, 1)
        .build();
    let swarm = on_bf(&s, P0, &BATTLEFLY_SWARM);
    assert!(s.has_keyword(swarm, Keyword::Flying));
    assert!(!s.has_keyword(swarm, Keyword::Deathtouch));
    let i = ability_index(&s, swarm, "gains deathtouch");
    let s = resolve_top(&activate(&s, P0, swarm, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(swarm, Keyword::Deathtouch));
}

/// Blight Pile: "{2}{B}, {T}: Each opponent loses X life, where X is the
/// number of creatures with defender you control."
#[test]
fn blight_pile_drains_by_defenders_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHT_PILE, GIBBERING_BARRICADE, GRIZZLY_BEARS])
        .battlefield(P1, &[BATTLEFLY_SWARM, BLIGHT_PILE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let pile = on_bf(&s, P0, &BLIGHT_PILE);
    let i = ability_index(&s, pile, "Each opponent loses");
    let s = resolve_top(&activate(&s, P0, pile, i, vec![], Payment::from_pool()).unwrap());
    // Two of ours (Pile, Barricade); the opponent's Pile doesn't count.
    assert_eq!(s.player(P1).life, 18);
}

/// Braids, Arisen Nightmare: at your end step you may sacrifice a permanent;
/// each opponent may sacrifice one sharing a card type, else loses 2 life
/// and you draw.
#[test]
fn braids_arisen_nightmare_makes_opponents_sacrifice_or_pay() {
    let setup = || {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[BRAIDS_ARISEN_NIGHTMARE, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        advance_until(&s, |s| s.pending.is_some())
    };
    let s = setup();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    // The opponent may sacrifice a creature; declining costs 2 and a card.
    let forest = on_bf(&s, P1, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land doesn't share a type with a creature"
    );
    let declined = settle_all(&choose(&s, P1, vec![]));
    assert_eq!(declined.player(P1).life, 18);
    assert_eq!(declined.player(P0).hand.len(), 1);
    assert!(declined.find_on_battlefield(P1, &HILL_GIANT).is_some());

    let giant = on_bf(&s, P1, &HILL_GIANT);
    let paid = settle_all(&choose(&s, P1, vec![giant]));
    assert!(paid.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(paid.player(P1).life, 20);
    assert_eq!(paid.player(P0).hand.len(), 0);

    // Declining to sacrifice at all does nothing.
    let s = choose(&setup(), P0, vec![]);
    assert_eq!(s.player(P1).life, 20);
}

/// Braids, Arisen Nightmare: "shares a card type with it" is about the
/// permanent as it was on the battlefield (rule 608.2h), so an animated land
/// lets the opponent sacrifice a creature.
#[test]
fn braids_arisen_nightmare_looks_at_the_permanent_as_it_was() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(
            P0,
            &[BRAIDS_ARISEN_NIGHTMARE, MISHRAS_GROUNDBREAKER, FOREST],
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let forest = on_bf(&s, P0, &FOREST);
    let breaker = on_bf(&s, P0, &MISHRAS_GROUNDBREAKER);
    let target = vec![Target::Object(forest)];
    let s = activate(&s, P0, breaker, 0, target, Payment::default()).unwrap();
    let s = advance_until(&resolve_top(&s), |s| s.pending.is_some());
    let s = choose(&s, P0, vec![forest]);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = settle_all(&choose(&s, P1, vec![giant]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Choking Miasma: "Kicker {G}. If this spell was kicked, put a +1/+1 counter
/// on a creature you control. All creatures get -2/-2 until end of turn."
#[test]
fn choking_miasma_shrinks_everything_and_saves_one_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[CHOKING_MIASMA])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let plain = resolve_top(&cast(&s, P0, &CHOKING_MIASMA, vec![], Payment::from_pool()));
    assert!(plain.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(plain.power(on_bf(&plain, P0, &SERRA_ANGEL)), Some(2));
    assert_eq!(plain.power(on_bf(&plain, P1, &HILL_GIANT)), Some(1));

    let k = resolve_top(&cast(&s, P0, &CHOKING_MIASMA, vec![], kick_pool(&[0])));
    let bears = on_bf(&k, P0, &GRIZZLY_BEARS);
    let k = choose(&k, P0, vec![bears]);
    assert_eq!(k.power(bears), Some(1), "3/3 with a counter, then -2/-2");
    assert!(k.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Cult Conscript: "This creature enters tapped. {1}{B}: Return this card
/// from your graveyard to the battlefield. Activate only if a non-Skeleton
/// creature died under your control this turn."
#[test]
fn cult_conscript_returns_after_a_non_skeleton_died() {
    let s = Scenario::new()
        .hand(P0, &[CUT_DOWN])
        .graveyard(P0, &[CULT_CONSCRIPT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let conscript = s.find_in_graveyard(P0, &CULT_CONSCRIPT).unwrap();
    let i = ability_index(&s, conscript, "Return this card");
    assert!(
        activate(&s, P0, conscript, i, vec![], Payment::from_pool()).is_err(),
        "nothing has died yet"
    );
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CUT_DOWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let conscript = s.find_in_graveyard(P0, &CULT_CONSCRIPT).unwrap();
    let s = resolve_top(&activate(&s, P0, conscript, i, vec![], Payment::from_pool()).unwrap());
    let back = on_bf(&s, P0, &CULT_CONSCRIPT);
    assert!(
        s.object(back).unwrap().tapped,
        "it returns, not cast: Conscript's own text says it enters tapped"
    );
}

/// Cult Conscript: a Skeleton dying doesn't count (itself is a Skeleton).
#[test]
fn cult_conscript_ignores_skeletons_dying() {
    let s = Scenario::new()
        .hand(P0, &[CUT_DOWN])
        .graveyard(P0, &[CULT_CONSCRIPT])
        .battlefield(P0, &[CULT_CONSCRIPT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let alive = on_bf(&s, P0, &CULT_CONSCRIPT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CUT_DOWN,
        vec![Target::Object(alive)],
        Payment::from_pool(),
    ));
    let conscript = s.find_in_graveyard(P0, &CULT_CONSCRIPT).unwrap();
    let i = ability_index(&s, conscript, "Return this card");
    assert!(activate(&s, P0, conscript, i, vec![], Payment::from_pool()).is_err());
}

/// Cut Down: "Destroy target creature with total power and toughness 5 or
/// less."
#[test]
fn cut_down_destroys_small_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[CUT_DOWN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &CUT_DOWN,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "3/3 is 6 total"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CUT_DOWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Drag to the Bottom: "Domain — Each creature gets -X/-X until end of turn,
/// where X is 1 plus the number of basic land types among lands you control."
#[test]
fn drag_to_the_bottom_shrinks_by_one_plus_domain() {
    let s = Scenario::new()
        .hand(P0, &[DRAG_TO_THE_BOTTOM])
        .battlefield(P0, &[SWAMP, FOREST, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAG_TO_THE_BOTTOM,
        vec![],
        Payment::from_pool(),
    ));
    // X = 3.
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(s.power(on_bf(&s, P0, &SERRA_ANGEL)), Some(1));
}

/// Eerie Soultender: "When this creature enters, mill three cards. {4}{B},
/// Exile this card from your graveyard: Return another target creature card
/// from your graveyard to your hand."
#[test]
fn eerie_soultender_mills_and_recurs_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[EERIE_SOULTENDER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &EERIE_SOULTENDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 3);

    let s = Scenario::new()
        .graveyard(P0, &[EERIE_SOULTENDER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let me = s.find_in_graveyard(P0, &EERIE_SOULTENDER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, me, "Return another");
    assert!(
        activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(me)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature card"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &EERIE_SOULTENDER).is_none());
}

/// Evolved Sleeper: its three abilities, each checking what it is.
#[test]
fn evolved_sleeper_evolves_in_three_steps() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLVED_SLEEPER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 15)
        .build();
    let sleeper = on_bf(&s, P0, &EVOLVED_SLEEPER);
    let a = ability_index(&s, sleeper, "becomes a Human Cleric");
    let b = ability_index(&s, sleeper, "If this creature is a Cleric");
    let c = ability_index(&s, sleeper, "If this creature is a Phyrexian");
    let run = |s: &GameState, i: usize| {
        resolve_top(&activate(s, P0, sleeper, i, vec![], Payment::from_pool()).unwrap())
    };
    // Neither conditional ability does anything yet.
    let s = run(&s, b);
    assert_eq!(s.power(sleeper), Some(1));
    assert!(!s.has_keyword(sleeper, Keyword::Deathtouch));
    let s = run(&s, c);
    assert_eq!(s.power(sleeper), Some(1));
    assert_eq!(s.player(P0).life, 20);

    let s = run(&s, a);
    assert_eq!(s.power(sleeper), Some(2));
    assert!(s.characteristics(sleeper).unwrap().has_subtype("Cleric"));
    let s = run(&s, c);
    assert_eq!(s.power(sleeper), Some(2), "not a Phyrexian yet");

    let s = run(&s, b);
    assert_eq!(s.power(sleeper), Some(3));
    assert!(s.has_keyword(sleeper, Keyword::Deathtouch));
    assert!(s.characteristics(sleeper).unwrap().has_subtype("Phyrexian"));
    assert!(s.characteristics(sleeper).unwrap().has_subtype("Human"));

    let s = run(&s, c);
    assert_eq!(s.power(sleeper), Some(4), "a +1/+1 counter");
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Extinguish the Light: "Destroy target creature or planeswalker. If its
/// mana value was 3 or less, you gain 3 life."
#[test]
fn extinguish_the_light_gains_life_for_cheap_targets() {
    let s = Scenario::new()
        .hand(P0, &[EXTINGUISH_THE_LIGHT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let angel = on_bf(&s, P1, &SERRA_ANGEL);
    let cheap = resolve_top(&cast(
        &s,
        P0,
        &EXTINGUISH_THE_LIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(cheap.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(cheap.player(P0).life, 23);
    let big = resolve_top(&cast(
        &s,
        P0,
        &EXTINGUISH_THE_LIGHT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(big.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(big.player(P0).life, 20);
}

/// Gibbering Barricade: "{2}{B}, Sacrifice a creature: You gain 1 life and
/// draw a card."
#[test]
fn gibbering_barricade_sacrifices_a_creature_for_life_and_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GIBBERING_BARRICADE, GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let barricade = on_bf(&s, P0, &GIBBERING_BARRICADE);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, barricade, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, barricade, i, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Knight of Dusk's Shadow: "Your opponents can't gain life. {1}{B}: This
/// creature gets +1/+1 until end of turn."
#[test]
fn knight_of_dusks_shadow_stops_opponents_gaining_life() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KNIGHT_OF_DUSKS_SHADOW, GIBBERING_BARRICADE, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[GIBBERING_BARRICADE, BEAR_CUB])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Black, 5)
        .build();
    let knight = on_bf(&s, P0, &KNIGHT_OF_DUSKS_SHADOW);
    assert!(s.has_keyword(knight, Keyword::Menace));
    let i = ability_index(&s, knight, "gets +1/+1");
    let s = resolve_top(&activate(&s, P0, knight, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(knight), Some(3));

    // Our Barricade gains us life.
    let barricade = s.find_all_on_battlefield(P0, &GIBBERING_BARRICADE)[0];
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let j = ability_index(&s, barricade, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, barricade, j, vec![], pay).unwrap());
    assert_eq!(s.player(P0).life, 21);

    // The opponent's doesn't (their turn, their mana).
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KNIGHT_OF_DUSKS_SHADOW])
        .battlefield(P1, &[GIBBERING_BARRICADE, BEAR_CUB])
        .unknown_library(P1, 2)
        .mana(P1, ManaType::Black, 3)
        .build();
    let barricade = on_bf(&s, P1, &GIBBERING_BARRICADE);
    let cub = on_bf(&s, P1, &BEAR_CUB);
    let j = ability_index(&s, barricade, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(cub)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P1, barricade, j, vec![], pay).unwrap());
    assert_eq!(s.player(P1).life, 20, "can't gain life");
    assert_eq!(s.player(P1).hand.len(), 1, "still draws");
}

/// Monstrous War-Leech: "Kicker {U}. As this creature enters, if it was
/// kicked, mill four cards. Its power and toughness are each equal to the
/// greatest mana value among cards in your graveyard."
#[test]
fn monstrous_war_leech_mills_when_kicked_and_counts_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[MONSTROUS_WAR_LEECH])
        .graveyard(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &MONSTROUS_WAR_LEECH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(plain.player(P0).graveyard.len(), 1);
    assert_eq!(
        plain.power(on_bf(&plain, P0, &MONSTROUS_WAR_LEECH)),
        Some(5)
    );

    let k = resolve_top(&cast(&s, P0, &MONSTROUS_WAR_LEECH, vec![], kick_pool(&[0])));
    assert_eq!(k.player(P0).graveyard.len(), 5);
    assert_eq!(k.toughness(on_bf(&k, P0, &MONSTROUS_WAR_LEECH)), Some(5));
}

/// Phyrexian Vivisector: "Whenever a creature you control dies, scry 1."
#[test]
fn phyrexian_vivisector_scries_when_your_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[CUT_DOWN])
        .battlefield(P0, &[PHYREXIAN_VIVISECTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = on_bf(&s, P1, &BEAR_CUB);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let after_theirs = settle_all(&cast(
        &s,
        P0,
        &CUT_DOWN,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(after_theirs.pending.is_none(), "an opponent's creature");
    let s = settle_all(&cast(
        &s,
        P0,
        &CUT_DOWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
}

/// Phyrexian Warhorse: kicker Soldier, and a sacrifice pump.
#[test]
fn phyrexian_warhorse_makes_a_soldier_when_kicked_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[PHYREXIAN_WARHORSE])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &PHYREXIAN_WARHORSE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty());
    assert!(plain.find_all_on_battlefield(P0, &PHYREXIAN_WARHORSE).len() == 1);
    assert_eq!(
        plain
            .permanents()
            .filter(|o| o.card.name == "Soldier Token")
            .count(),
        0
    );

    let k = settle_all(&cast(&s, P0, &PHYREXIAN_WARHORSE, vec![], kick_pool(&[0])));
    let soldier = k
        .permanents()
        .find(|o| o.card.name == "Soldier Token")
        .expect("a Soldier")
        .id;

    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_WARHORSE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let horse = on_bf(&s, P0, &PHYREXIAN_WARHORSE);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, horse, "Sacrifice another creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            horse,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(horse)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, horse, i, vec![], pay).unwrap());
    assert_eq!(s.power(horse), Some(5));
    assert_eq!(s.toughness(horse), Some(4));
    let _ = soldier;
}

/// The Raven Man: "At the beginning of each end step, if a player discarded a
/// card this turn, create a 1/1 black Bird creature token with flying and
/// 'This token can't block.' {3}{B}, {T}: Each opponent discards a card.
/// Activate only as a sorcery."
#[test]
fn the_raven_man_makes_birds_after_a_discard() {
    let setup = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[THE_RAVEN_MAN])
            .hand(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let s = setup();
    let raven = on_bf(&s, P0, &THE_RAVEN_MAN);
    let i = ability_index(&s, raven, "Each opponent discards");
    let s = resolve_top(&activate(&s, P0, raven, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle_all(&s);
    let bird = s
        .permanents()
        .find(|o| o.card.name == "Bird Token")
        .expect("a Bird")
        .id;
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert_eq!(s.power(bird), Some(1));

    // No discard, no Bird.
    let s = advance_until(&setup(), |s| {
        s.turn.step == Step::End && s.priority.is_some()
    });
    let s = settle_all(&s);
    assert!(s.permanents().all(|o| o.card.name != "Bird Token"));
}

/// Sengir Connoisseur: "Flying. Whenever one or more other creatures die,
/// put a +1/+1 counter on this creature. This ability triggers only once each
/// turn."
#[test]
fn sengir_connoisseur_grows_once_each_turn() {
    let s = Scenario::new()
        .hand(P0, &[CUT_DOWN, CUT_DOWN])
        .battlefield(P0, &[SENGIR_CONNOISSEUR])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let me = on_bf(&s, P0, &SENGIR_CONNOISSEUR);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let cub = on_bf(&s, P1, &BEAR_CUB);
    let s = settle_all(&cast(
        &s,
        P0,
        &CUT_DOWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(me), Some(4));
    let s = settle_all(&cast(
        &s,
        P0,
        &CUT_DOWN,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(me), Some(4), "only once each turn");
}

/// Shadow Prophecy: "Domain — Look at the top X cards of your library, where
/// X is the number of basic land types among lands you control. Put up to two
/// of them into your hand and the rest into your graveyard. You lose 2 life."
#[test]
fn shadow_prophecy_looks_at_domain_cards() {
    let s = Scenario::new()
        .hand(P0, &[SHADOW_PROPHECY])
        .battlefield(P0, &[SWAMP, FOREST, ISLAND])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let top = s.player(P0).library[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHADOW_PROPHECY,
        vec![],
        Payment::from_pool(),
    ));
    // Three cards seen; take one.
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.player(P0).graveyard.len(),
        2 + 1,
        "two left, plus the spell"
    );
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).life, 18);
}

/// Shadow-Rite Priest: "Other Clerics you control get +1/+1. {3}{B}{B}, {T},
/// Sacrifice another Cleric: Search your library for a black creature card,
/// put it onto the battlefield, then shuffle."
#[test]
fn shadow_rite_priest_pumps_clerics_and_reanimates_a_black_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_RITE_PRIEST, EERIE_SOULTENDER, GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL, BATTLEFLY_SWARM])
        .mana(P0, ManaType::Black, 5)
        .build();
    let priest = on_bf(&s, P0, &SHADOW_RITE_PRIEST);
    let cleric = on_bf(&s, P0, &EERIE_SOULTENDER);
    assert_eq!(s.power(cleric), Some(4));
    assert_eq!(s.power(priest), Some(2), "other Clerics only");
    assert_eq!(s.power(on_bf(&s, P0, &GRIZZLY_BEARS)), Some(2));
    let i = ability_index(&s, priest, "Search your library");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(cleric)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, priest, i, vec![], pay).unwrap());
    let swarm = find_in_library(&s, P0, &BATTLEFLY_SWARM).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "white"
    );
    let s = choose(&s, P0, vec![swarm]);
    assert!(s.find_on_battlefield(P0, &BATTLEFLY_SWARM).is_some());
    assert!(s.find_in_graveyard(P0, &EERIE_SOULTENDER).is_some());
}

/// Sheoldred, the Apocalypse: "Deathtouch. Whenever you draw a card, you gain
/// 2 life. Whenever an opponent draws a card, they lose 2 life."
#[test]
fn sheoldred_the_apocalypse_drains_draws() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SHEOLDRED_THE_APOCALYPSE, GIBBERING_BARRICADE, GRIZZLY_BEARS],
        )
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let barricade = on_bf(&s, P0, &GIBBERING_BARRICADE);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, barricade, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = settle_all(&activate(&s, P0, barricade, i, vec![], pay).unwrap());
    assert_eq!(s.player(P0).life, 20 + 1 + 2);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SHEOLDRED_THE_APOCALYPSE])
        .battlefield(P1, &[GIBBERING_BARRICADE, GRIZZLY_BEARS])
        .unknown_library(P1, 2)
        .mana(P1, ManaType::Black, 3)
        .build();
    let barricade = on_bf(&s, P1, &GIBBERING_BARRICADE);
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, barricade, "Sacrifice a creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = settle_all(&activate(&s, P1, barricade, i, vec![], pay).unwrap());
    assert_eq!(s.player(P1).life, 20 + 1 - 2);
    assert_eq!(s.player(P0).life, 20);
}

/// Sheoldred's Restoration: "Kicker {2}{W}. Return target creature card from
/// your graveyard to the battlefield. If this spell was kicked, you gain life
/// equal to that card's mana value. Otherwise, you lose that much life.
/// Exile Sheoldred's Restoration."
#[test]
fn sheoldreds_restoration_gains_or_loses_life() {
    let s = Scenario::new()
        .hand(P0, &[SHEOLDREDS_RESTORATION])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &SHEOLDREDS_RESTORATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(plain.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(plain.player(P0).life, 15);
    assert!(
        plain
            .find_in_graveyard(P0, &SHEOLDREDS_RESTORATION)
            .is_none()
    );
    assert!(
        plain
            .exile
            .iter()
            .any(|id| plain.object(*id).unwrap().card.name == "Sheoldred's Restoration")
    );

    let k = resolve_top(&cast(
        &s,
        P0,
        &SHEOLDREDS_RESTORATION,
        vec![Target::Object(angel)],
        kick_pool(&[0]),
    ));
    assert_eq!(k.player(P0).life, 25);
}

/// Splatter Goblin: "When this creature dies, target creature an opponent
/// controls gets -1/-1 until end of turn."
#[test]
fn splatter_goblin_shrinks_an_opponents_creature_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[CUT_DOWN])
        .battlefield(P0, &[SPLATTER_GOBLIN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let goblin = on_bf(&s, P0, &SPLATTER_GOBLIN);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &CUT_DOWN,
        vec![Target::Object(goblin)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(s.power(giant), Some(2));
    assert_eq!(s.toughness(giant), Some(2));
}

/// Tattered Apparition: "Flying. {1}{B}: This creature gets +1/+1 until end
/// of turn."
#[test]
fn tattered_apparition_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[TATTERED_APPARITION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let me = on_bf(&s, P0, &TATTERED_APPARITION);
    assert!(s.has_keyword(me, Keyword::Flying));
    let i = ability_index(&s, me, "gets +1/+1");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(me), Some(3));
    assert_eq!(s.toughness(me), Some(3));
}

/// Toxic Abomination: "When this creature enters, you lose 2 life."
#[test]
fn toxic_abomination_costs_two_life() {
    let s = Scenario::new()
        .hand(P0, &[TOXIC_ABOMINATION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &TOXIC_ABOMINATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
}

/// Tribute to Urborg: "Kicker {1}{U}. Target creature gets -2/-2 until end of
/// turn. If this spell was kicked, that creature gets an additional -1/-1 for
/// each instant and sorcery card in your graveyard."
#[test]
fn tribute_to_urborg_shrinks_more_when_kicked() {
    let s = Scenario::new()
        .hand(P0, &[TRIBUTE_TO_URBORG])
        .graveyard(P0, &[LIGHTNING_BOLT, CUT_DOWN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &TRIBUTE_TO_URBORG,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.power(giant), Some(1));
    let k = resolve_top(&cast(
        &s,
        P0,
        &TRIBUTE_TO_URBORG,
        vec![Target::Object(giant)],
        kick_pool(&[0]),
    ));
    assert!(k.find_in_graveyard(P1, &HILL_GIANT).is_some(), "-4/-4");
}

/// Urborg Repossession: "Kicker {1}{G}. Return target creature card from your
/// graveyard to your hand. You gain 2 life. If this spell was kicked, return
/// another target permanent card from your graveyard to your hand."
#[test]
fn urborg_repossession_returns_one_or_two_cards() {
    let s = Scenario::new()
        .hand(P0, &[URBORG_REPOSSESSION])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &URBORG_REPOSSESSION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(plain.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(plain.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(plain.player(P0).life, 22);

    assert!(
        try_cast(
            &s,
            P0,
            &URBORG_REPOSSESSION,
            vec![Target::Object(bears), Target::Object(bolt)],
            kick_pool(&[0])
        )
        .is_err(),
        "a permanent card"
    );
    let k = resolve_top(&cast(
        &s,
        P0,
        &URBORG_REPOSSESSION,
        vec![Target::Object(bears), Target::Object(forest)],
        kick_pool(&[0]),
    ));
    assert!(k.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(k.find_in_hand(P0, &FOREST).is_some());
}

/// Urborg Repossession: "another target permanent card" can't be the
/// creature card already targeted (rule 115.3; ruling).
#[test]
fn urborg_repossession_second_target_must_be_another_card() {
    let s = Scenario::new()
        .hand(P0, &[URBORG_REPOSSESSION])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &URBORG_REPOSSESSION,
            vec![Target::Object(bears), Target::Object(bears)],
            kick_pool(&[0])
        )
        .is_err(),
        "the same card twice"
    );
}

/// Tyrannical Pitlord: "Flying, trample. As this creature enters, choose
/// another creature you control. The chosen creature gets +3/+3 and has
/// flying. When this creature leaves the battlefield, sacrifice the chosen
/// creature."
#[test]
fn tyrannical_pitlord_empowers_a_creature_and_takes_it_along() {
    let s = Scenario::new()
        .hand(P0, &[TYRANNICAL_PITLORD, EXTINGUISH_THE_LIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 10)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &TYRANNICAL_PITLORD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "asks for the creature to choose");
    let s = choose(&s, P0, vec![bears]);
    let s = settle_all(&s);
    assert_eq!(s.power(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let giant = on_bf(&s, P0, &HILL_GIANT);
    assert_eq!(s.power(giant), Some(3), "only the chosen one");
    assert!(!s.has_keyword(giant, Keyword::Flying));

    let pitlord = on_bf(&s, P0, &TYRANNICAL_PITLORD);
    let s = cast(
        &s,
        P0,
        &EXTINGUISH_THE_LIGHT,
        vec![Target::Object(pitlord)],
        Payment::from_pool(),
    );
    let s = settle_all(&s);
    assert!(s.find_in_graveyard(P0, &TYRANNICAL_PITLORD).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Tyrannical Pitlord (ruling; rule 701.21a): if you don't control the
/// chosen creature when the Pitlord leaves, it isn't sacrificed.
#[test]
fn tyrannical_pitlord_cant_sacrifice_a_creature_you_no_longer_control() {
    let s = Scenario::new()
        .hand(P0, &[TYRANNICAL_PITLORD, EXTINGUISH_THE_LIGHT])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 10)
        .build();
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TYRANNICAL_PITLORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle_all(&choose(&s, P0, vec![bears]));
    let s = give_away(&s, P0, bears);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    let pitlord = on_bf(&s, P0, &TYRANNICAL_PITLORD);
    let s = settle_all(&cast(
        &s,
        P0,
        &EXTINGUISH_THE_LIGHT,
        vec![Target::Object(pitlord)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &TYRANNICAL_PITLORD).is_some());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "you can't sacrifice it"
    );
}

/// Writhing Necromass: "This spell costs {1} less to cast for each creature
/// card in your graveyard. Deathtouch."
#[test]
fn writhing_necromass_costs_less_per_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[WRITHING_NECROMASS])
        .graveyard(
            P0,
            &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, LIGHTNING_BOLT],
        )
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WRITHING_NECROMASS,
        vec![],
        Payment::from_pool(),
    ));
    let me = on_bf(&s, P0, &WRITHING_NECROMASS);
    assert!(s.has_keyword(me, Keyword::Deathtouch));

    let s = Scenario::new()
        .hand(P0, &[WRITHING_NECROMASS])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .build();
    assert!(
        try_cast(&s, P0, &WRITHING_NECROMASS, vec![], Payment::from_pool()).is_err(),
        "costs {{5}}{{B}} with one creature card"
    );
}

/// "That card's mana value" is the one it had in the graveyard, not that of
/// what it entered as a copy of, chosen (Clone) or not (Essence of the
/// Wild).
#[test]
fn sheoldreds_restoration_counts_the_card_in_the_graveyard() {
    let run = |mine: &[OracleId], card: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[SHEOLDREDS_RESTORATION])
            .battlefield(P0, mine)
            .battlefield(P1, &[SERRA_ANGEL])
            .graveyard(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Black, 4)
            .build();
        let target = vec![Target::Object(s.find_in_graveyard(P0, &card).unwrap())];
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHEOLDREDS_RESTORATION,
            target,
            Payment::from_pool(),
        ));
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = match s.pending {
            Some(_) => choose(&s, P0, vec![angel]),
            None => s,
        };
        s.player(P0).life
    };
    assert_eq!(run(&[ESSENCE_OF_THE_WILD], GRIZZLY_BEARS), 18);
    assert_eq!(run(&[], CLONE), 16);
}
