//! Behaviour tests for the multicolour Hour of Devastation (HOU) cards, each
//! checked against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Aftermath (rule 702.127) -----

/// Farm destroys an attacking or blocking creature.
#[test]
fn farm_destroys_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[FARM_MARKET])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let card = s.find_in_hand(P0, &FARM_MARKET).unwrap();
    // Not a creature that isn't in combat.
    assert!(
        try_cast_half(
            &s,
            P0,
            card,
            SplitHalf::Left,
            vec![Target::Object(giant)],
            0
        )
        .is_err()
    );
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &FARM_MARKET,
        vec![Target::Object(bears)],
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Market (aftermath) draws two cards, then discards two.
#[test]
fn market_draws_two_then_discards_two() {
    let s = Scenario::new()
        .graveyard(P0, &[FARM_MARKET])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast_aftermath(&s, P0, &FARM_MARKET, vec![], 0));
    assert_eq!(s.player(P0).hand.len(), 3);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    exiled(&s, &FARM_MARKET);
}

/// Consign returns a nonland permanent to its owner's hand; Oblivion
/// (aftermath) makes an opponent discard two cards.
#[test]
fn consign_oblivion_bounces_then_strips_two() {
    let s = Scenario::new()
        .hand(P0, &[CONSIGN_OBLIVION])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK, CANCEL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &CONSIGN_OBLIVION,
        vec![Target::Object(giant)],
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &CONSIGN_OBLIVION,
        vec![Target::Player(P1)],
        0,
    ));
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let cancel = s.find_in_hand(P1, &CANCEL).unwrap();
    let s = choose(&s, P1, vec![shock, cancel]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    exiled(&s, &CONSIGN_OBLIVION);
}

/// Claim returns a creature card with mana value 2 or less from your
/// graveyard to the battlefield; Fame (aftermath) gives +2/+0 and haste.
#[test]
fn claim_fame_reanimates_then_hastes() {
    let s = Scenario::new()
        .hand(P0, &[CLAIM_FAME])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &CLAIM_FAME).unwrap();
    // Hill Giant's mana value is 4.
    assert!(
        try_cast_half(
            &s,
            P0,
            card,
            SplitHalf::Left,
            vec![Target::Object(giant)],
            0
        )
        .is_err()
    );
    let dead = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &CLAIM_FAME,
        vec![Target::Object(dead)],
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &CLAIM_FAME,
        vec![Target::Object(bears)],
        0,
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Haste));
    exiled(&s, &CLAIM_FAME);
}

/// Struggle deals damage equal to the number of lands you control;
/// Survive (aftermath) has each player shuffle their graveyard into their
/// library.
#[test]
fn struggle_survive_counts_lands_then_recycles_graveyards() {
    let s = Scenario::new()
        .hand(P0, &[STRUGGLE_SURVIVE])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT, SIEGE_WURM])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &STRUGGLE_SURVIVE,
        vec![Target::Object(giant)],
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&cast_aftermath(&s, P0, &STRUGGLE_SURVIVE, vec![], 0));
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    assert!(find_in_library(&s, P0, &LLANOWAR_ELVES).is_some());
    assert!(find_in_library(&s, P1, &HILL_GIANT).is_some());
    exiled(&s, &STRUGGLE_SURVIVE);
}

/// Appeal gives trample and +X/+X, X the number of creatures you control;
/// Authority (aftermath) taps up to two opposing creatures and gives your
/// creatures vigilance.
#[test]
fn appeal_authority_pumps_then_taps_two() {
    let s = Scenario::new()
        .hand(P0, &[APPEAL_AUTHORITY])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SIEGE_WURM, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &APPEAL_AUTHORITY,
        vec![Target::Object(bears)],
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &APPEAL_AUTHORITY,
        vec![Target::Object(wurm), Target::Object(angel)],
        0,
    ));
    assert!(s.object(wurm).unwrap().tapped && s.object(angel).unwrap().tapped);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Vigilance));
    exiled(&s, &APPEAL_AUTHORITY);
}

/// Leave returns any number of permanents you own to your hand; Chance
/// (aftermath) discards any number of cards, then draws that many.
#[test]
fn leave_chance_returns_permanents_then_rummages() {
    let s = Scenario::new()
        .hand(P0, &[LEAVE_CHANCE])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand(P0, &LEAVE_CHANCE).unwrap();
    // Only permanents you own.
    assert!(
        try_cast_half(
            &s,
            P0,
            card,
            SplitHalf::Left,
            vec![Target::Object(giant)],
            0
        )
        .is_err()
    );
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &LEAVE_CHANCE,
        vec![Target::Object(bears), Target::Object(forest)],
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = resolve_top(&cast_aftermath(&s, P0, &LEAVE_CHANCE, vec![], 0));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    exiled(&s, &LEAVE_CHANCE);
}

/// Reason scries 3; Believe (aftermath) looks at the top card and may put
/// it onto the battlefield if it's a creature card, else into your hand.
#[test]
fn reason_believe_scries_then_cheats_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[REASON_BELIEVE])
        .library(P0, &[SIEGE_WURM, FOREST, HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = keep_all(&resolve_top(&cast_first_half(
        &s,
        P0,
        &REASON_BELIEVE,
        vec![],
    )));
    let s = resolve_top(&cast_aftermath(&s, P0, &REASON_BELIEVE, vec![], 0));
    let wurm = find_in_library(&s, P0, &SIEGE_WURM).unwrap();
    let s = choose(&s, P0, vec![wurm]);
    assert!(s.find_on_battlefield(P0, &SIEGE_WURM).is_some());
    exiled(&s, &REASON_BELIEVE);
}

/// Believe: a card that isn't a creature card (or one you don't put onto
/// the battlefield) goes into your hand.
#[test]
fn believe_puts_a_noncreature_card_into_your_hand() {
    let s = Scenario::new()
        .graveyard(P0, &[REASON_BELIEVE])
        .library(P0, &[FOREST, HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_aftermath(&s, P0, &REASON_BELIEVE, vec![], 0));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Grind puts a -1/-1 counter on each of up to two creatures; Dust
/// (aftermath) exiles any number of creatures with -1/-1 counters.
#[test]
fn grind_dust_marks_then_exiles() {
    let s = Scenario::new()
        .hand(P0, &[GRIND_DUST])
        .battlefield(P1, &[HILL_GIANT, SIEGE_WURM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::White, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &GRIND_DUST,
        vec![Target::Object(giant), Target::Object(wurm)],
    ));
    assert_eq!(s.power(giant), Some(2));
    assert_eq!(s.power(wurm), Some(4));
    let card = s.find_in_graveyard(P0, &GRIND_DUST).unwrap();
    // Only creatures with -1/-1 counters.
    assert!(
        try_cast_half(
            &s,
            P0,
            card,
            SplitHalf::Right,
            vec![Target::Object(bears)],
            0
        )
        .is_err()
    );
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &GRIND_DUST,
        vec![Target::Object(giant), Target::Object(wurm)],
        0,
    ));
    exiled(&s, &HILL_GIANT);
    exiled(&s, &SIEGE_WURM);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    exiled(&s, &GRIND_DUST);
}

/// Refuse deals damage to a spell's controller equal to its mana value;
/// Cooperate (aftermath, an instant) copies an instant or sorcery spell.
#[test]
fn refuse_cooperate_punishes_then_copies() {
    let s = Scenario::new()
        .hand(P1, &[SIEGE_WURM])
        .hand(P0, &[REFUSE_COOPERATE, SHOCK])
        .mana(P1, ManaType::Green, 7)
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Blue, 4)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &SIEGE_WURM, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let wurm = spell_at(&s, 0);
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &REFUSE_COOPERATE,
        vec![Target::Object(wurm)],
    ));
    assert_eq!(s.player(P1).life, 13);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 1);
    let s = cast_aftermath(&s, P0, &REFUSE_COOPERATE, vec![Target::Object(shock)], 0);
    let mut s = resolve_top(&s);
    for _ in 0..4 {
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        }
    }
    assert_eq!(s.player(P1).life, 9);
    exiled(&s, &REFUSE_COOPERATE);
}

/// Driven: until end of turn, creatures you control gain trample and "deal
/// combat damage to a player: draw a card"; Despair (aftermath): menace and
/// "that player discards a card".
#[test]
fn driven_despair_draws_and_discards_on_combat_damage() {
    let s = Scenario::new()
        .hand(P0, &[DRIVEN_DESPAIR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_first_half(&s, P0, &DRIVEN_DESPAIR, vec![]));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = resolve_top(&cast_aftermath(&s, P0, &DRIVEN_DESPAIR, vec![], 0));
    assert!(s.has_keyword(bears, Keyword::Menace));
    exiled(&s, &DRIVEN_DESPAIR);
    let hand = s.player(P0).hand.len();
    let mut s = hit_unblocked(&s, bears);
    for _ in 0..4 {
        if s.pending.is_some() {
            let shock = s.find_in_hand(P1, &SHOCK).unwrap();
            s = choose(&s, P1, vec![shock]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        }
    }
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

// ----- Exert as it attacks (rule 701.43d) -----

/// Resolute Survivors: whenever you exert a creature, it deals 1 damage to
/// each opponent and you gain 1 life.
#[test]
fn resolute_survivors_drains_when_you_exert() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[RESOLUTE_SURVIVORS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &RESOLUTE_SURVIVORS).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn minus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn wither() -> CardDefinition {
    CardDefinition::instant(OracleId::new("hou-m-wither"), "Test Wither", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(1),
        },
    )
}

// ----- Bloodwater Entity -------------------------------------------------------------------

#[test]
fn bloodwater_entity_may_stack_an_instant_or_sorcery_on_your_library() {
    for (answer, on_top) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .hand(P0, &[BLOODWATER_ENTITY])
            .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BLOODWATER_ENTITY,
            vec![],
            Payment::from_pool(),
        ));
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
            "an instant or sorcery card"
        );
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
        let s = option(&s, P0, answer);
        assert_eq!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(), on_top);
        let entity = s.find_on_battlefield(P0, &BLOODWATER_ENTITY).unwrap();
        assert!(s.has_keyword(entity, Keyword::Flying));
    }
}

// ----- The Locust God ----------------------------------------------------------------------

#[test]
fn the_locust_god_makes_an_insect_whenever_you_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_LOCUST_GOD])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Insect Token"), 2, "one per card drawn");
    let insect = s
        .permanents()
        .find(|o| o.card.name == "Insect Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(stats(&s, insect), (Some(1), Some(1)));
    assert!(s.has_keyword(insect, Keyword::Flying));
    assert!(s.has_keyword(insect, Keyword::Haste));
    let god = s.find_on_battlefield(P0, &THE_LOCUST_GOD).unwrap();
    assert!(s.has_keyword(god, Keyword::Flying));
}

#[test]
fn the_locust_god_loots_for_four_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_LOCUST_GOD])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let god = s.find_on_battlefield(P0, &THE_LOCUST_GOD).unwrap();
    let i = ability_index(&s, god, "Draw a card, then discard");
    let s = settle(&activate(&s, P0, god, i, vec![], Payment::from_pool()).unwrap());
    let s = settle(&s);
    let card = s.player(P0).hand[0];
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![card])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Insect Token"), 1);
}

#[test]
fn the_locust_god_returns_to_hand_at_the_next_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_LOCUST_GOD])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let god = s.find_on_battlefield(P0, &THE_LOCUST_GOD).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(god)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &THE_LOCUST_GOD).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &THE_LOCUST_GOD).is_some());
}

// ----- Nicol Bolas, God-Pharaoh ------------------------------------------------------------

#[test]
fn nicol_bolas_god_pharaoh_plus_two_exiles_until_a_nonland_and_casts_it_free() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_GOD_PHARAOH])
        .library(P1, &[FOREST, FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .build();
    let bolas = s.find_on_battlefield(P0, &NICOL_BOLAS_GOD_PHARAOH).unwrap();
    let i = ability_index(&s, bolas, "Target opponent exiles");
    let s = settle(
        &activate(
            &s,
            P0,
            bolas,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(loyalty(&s, bolas), 9);
    assert_eq!(s.exile.len(), 3, "two Forests and the Bolt");
    let bolt = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .unwrap();
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn nicol_bolas_god_pharaoh_plus_one_exiles_two_cards_from_each_opponents_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_GOD_PHARAOH])
        .hand(P1, &[FOREST, MOUNTAIN, PLAINS])
        .build();
    let bolas = s.find_on_battlefield(P0, &NICOL_BOLAS_GOD_PHARAOH).unwrap();
    let i = ability_index(&s, bolas, "exiles two cards");
    let s = settle(&activate(&s, P0, bolas, i, vec![], Payment::default()).unwrap());
    let two: Vec<ObjectId> = s.player(P1).hand[..2].to_vec();
    let s = choose(&s, P1, two);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.exile.len(), 2);
}

#[test]
fn nicol_bolas_god_pharaoh_minus_four_and_minus_twelve() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_GOD_PHARAOH, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
        .build();
    let bolas = s.find_on_battlefield(P0, &NICOL_BOLAS_GOD_PHARAOH).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, bolas, "7 damage");
    assert!(
        activate(
            &s,
            P0,
            bolas,
            i,
            vec![Target::Object(mine)],
            Payment::default()
        )
        .is_err()
    );
    assert!(
        activate(
            &s,
            P0,
            bolas,
            i,
            vec![Target::Player(P0)],
            Payment::default()
        )
        .is_err()
    );
    let hit = settle(
        &activate(
            &s,
            P0,
            bolas,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(hit.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let face = settle(
        &activate(
            &s,
            P0,
            bolas,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(face.player(P1).life, 13);

    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_GOD_PHARAOH, GRIZZLY_BEARS])
        .counters(P0, &NICOL_BOLAS_GOD_PHARAOH, CounterKind::Loyalty, 5)
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
        .build();
    let bolas = s.find_on_battlefield(P0, &NICOL_BOLAS_GOD_PHARAOH).unwrap();
    let i = ability_index(&s, bolas, "Exile each nonland permanent");
    let s = settle(&activate(&s, P0, bolas, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some(), "a land");
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(), "yours");
}

// ----- Obelisk Spider ----------------------------------------------------------------------

#[test]
fn obelisk_spider_marks_creatures_it_damages_and_drains_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[OBELISK_SPIDER])
        .battlefield(P1, &[HYENA_PACK])
        .build();
    let spider = s.find_on_battlefield(P0, &OBELISK_SPIDER).unwrap();
    let angel = s.find_on_battlefield(P1, &HYENA_PACK).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[spider], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, spider);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert_eq!(minus(&s, angel), 1, "one counter for the damage");
    assert_eq!(s.player(P1).life, 19, "and one drain for the counter");
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn obelisk_spider_drains_only_for_counters_you_put() {
    let s = Scenario::new()
        .battlefield(P0, &[OBELISK_SPIDER])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, wither())
        .card_in_hand(P1, wither())
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let id = OracleId::new("hou-m-wither");
    let s = settle(&cast(
        &s,
        P0,
        &id,
        vec![Target::Object(angel)],
        Payment::default(),
    ));
    assert_eq!(s.player(P1).life, 19);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &id,
        vec![Target::Object(angel)],
        Payment::default(),
    ));
    assert_eq!(s.player(P1).life, 19, "no second drain");
}

// ----- River Hoopoe ------------------------------------------------------------------------

#[test]
fn river_hoopoe_gains_life_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVER_HOOPOE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let hoopoe = s.find_on_battlefield(P0, &RIVER_HOOPOE).unwrap();
    assert!(s.has_keyword(hoopoe, Keyword::Flying));
    let i = ability_index(&s, hoopoe, "gain 2 life");
    let s = settle(&activate(&s, P0, hoopoe, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Samut, the Tested -------------------------------------------------------------------

#[test]
fn samut_the_tested_gives_double_strike_and_divides_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_THE_TESTED, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .build();
    let samut = s.find_on_battlefield(P0, &SAMUT_THE_TESTED).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plus = ability_index(&s, samut, "double strike");
    let none = settle(&activate(&s, P0, samut, plus, vec![], Payment::default()).unwrap());
    assert_eq!(loyalty(&none, samut), 5);
    let with = settle(
        &activate(
            &s,
            P0,
            samut,
            plus,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(with.has_keyword(bears, Keyword::DoubleStrike));
    let split = ability_index(&s, samut, "divided");
    let one = settle(
        &activate(
            &s,
            P0,
            samut,
            split,
            vec![Target::Object(angel), Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(one.object(angel).unwrap().damage, 2);
    let two = settle(
        &activate(
            &s,
            P0,
            samut,
            split,
            vec![Target::Object(lions), Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(two.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(two.player(P1).life, 19);
}

#[test]
fn samut_the_tested_ultimate_fetches_two_creatures_or_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_THE_TESTED])
        .counters(P0, &SAMUT_THE_TESTED, CounterKind::Loyalty, 3)
        .library(
            P0,
            &[FOREST, SERRA_ANGEL, GIDEON_OF_THE_TRIALS, GRIZZLY_BEARS],
        )
        .build();
    let samut = s.find_on_battlefield(P0, &SAMUT_THE_TESTED).unwrap();
    let i = ability_index(&s, samut, "Search your library");
    let s = settle(&activate(&s, P0, samut, i, vec![], Payment::default()).unwrap());
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let gideon = find_in_library(&s, P0, &GIDEON_OF_THE_TRIALS).unwrap();
    let s = choose(&s, P0, vec![angel, gideon]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GIDEON_OF_THE_TRIALS).is_some());
}

// ----- The Scarab God ----------------------------------------------------------------------

#[test]
fn the_scarab_god_drains_and_scries_for_each_zombie_at_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SCARAB_GOD, DUTIFUL_SERVANTS, CURSED_MINOTAUR])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = resolve_top(&s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ) {
        keep_all(&s)
    } else {
        s
    };
    assert_eq!(s.player(P1).life, 18, "two Zombies");
}

#[test]
fn the_scarab_god_reanimates_a_creature_card_as_a_four_four_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SCARAB_GOD])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let god = s.find_on_battlefield(P0, &THE_SCARAB_GOD).unwrap();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, god, "Exile target creature card");
    let s = settle(
        &activate(
            &s,
            P0,
            god,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Serra Angel" && o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    let c = s.characteristics(token).unwrap();
    assert_eq!(stats(&s, token), (Some(4), Some(4)));
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(c.subtypes, vec!["Zombie".to_string()]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none(), "exiled");
}

#[test]
fn the_scarab_god_returns_to_hand_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SCARAB_GOD])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let god = s.find_on_battlefield(P0, &THE_SCARAB_GOD).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(god)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &THE_SCARAB_GOD).is_some());
}

// ----- The Scorpion God --------------------------------------------------------------------

#[test]
fn the_scorpion_god_draws_when_a_creature_with_a_counter_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SCORPION_GOD])
        .battlefield(P1, &[SERRA_ANGEL, HYENA_PACK])
        .counters(P1, &HYENA_PACK, CounterKind::MinusOneMinusOne, 2)
        .hand(P0, &[MURDER, MURDER])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &HYENA_PACK).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    eprintln!(
        "HAND {:?}",
        s.player(P0)
            .hand
            .iter()
            .map(|i| s.object(*i).unwrap().card.name.clone())
            .collect::<Vec<_>>()
    );
    assert!(s.find_in_hand(P0, &FOREST).is_none(), "no counter: no card");
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_none(), "only one card");
}

#[test]
fn the_scorpion_god_marks_another_creature_and_returns_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SCORPION_GOD])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let god = s.find_on_battlefield(P0, &THE_SCORPION_GOD).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, god, "Put a -1/-1 counter");
    assert!(
        activate(
            &s,
            P0,
            god,
            i,
            vec![Target::Object(god)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            god,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(minus(&s, angel), 1);
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(god)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &THE_SCORPION_GOD).is_some());
}

// ----- Unraveling Mummy --------------------------------------------------------------------

#[test]
fn unraveling_mummy_gives_an_attacking_zombie_lifelink_or_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[UNRAVELING_MUMMY, GRIZZLY_BEARS])
        .battlefield(P0, &[PLAINS, PLAINS, SWAMP, SWAMP])
        .build();
    let mummy = s.find_on_battlefield(P0, &UNRAVELING_MUMMY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let life = ability_index(&s, mummy, "lifelink");
    let death = ability_index(&s, mummy, "deathtouch");
    assert!(
        activate(
            &s,
            P0,
            mummy,
            life,
            vec![Target::Object(mummy)],
            Payment::tap(&plains)
        )
        .is_err(),
        "not attacking"
    );
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[mummy], P1);
    assert!(
        activate(
            &s,
            P0,
            mummy,
            life,
            vec![Target::Object(bears)],
            Payment::tap(&plains)
        )
        .is_err(),
        "an attacking Zombie only"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            mummy,
            life,
            vec![Target::Object(mummy)],
            Payment::tap(&plains),
        )
        .unwrap(),
    );
    let s = settle(
        &activate(
            &s,
            P0,
            mummy,
            death,
            vec![Target::Object(mummy)],
            Payment::tap(&swamps),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(mummy, Keyword::Lifelink));
    assert!(s.has_keyword(mummy, Keyword::Deathtouch));
}

// ----- Nicol Bolas, the Deceiver -----------------------------------------------------------

#[test]
fn nicol_bolas_the_deceiver_plus_three_torments_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_THE_DECEIVER])
        .hand(P1, &[FOREST])
        .build();
    let bolas = s
        .find_on_battlefield(P0, &NICOL_BOLAS_THE_DECEIVER)
        .unwrap();
    let i = ability_index(&s, bolas, "loses 3 life");
    let s = settle(&activate(&s, P0, bolas, i, vec![], Payment::default()).unwrap());
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let declined = choose(&s, P1, vec![]);
    assert_eq!(declined.player(P1).life, 17);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let paid = choose(&s, P1, vec![forest]);
    assert_eq!(paid.player(P1).life, 20);
}

#[test]
fn nicol_bolas_the_deceiver_minus_three_destroys_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_THE_DECEIVER])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST])
        .build();
    let bolas = s
        .find_on_battlefield(P0, &NICOL_BOLAS_THE_DECEIVER)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, bolas, "Destroy target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            bolas,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn nicol_bolas_the_deceiver_ultimate_deals_seven_and_draws_seven() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_THE_DECEIVER])
        .counters(P0, &NICOL_BOLAS_THE_DECEIVER, CounterKind::Loyalty, 6)
        .unknown_library(P0, 10)
        .build();
    let bolas = s
        .find_on_battlefield(P0, &NICOL_BOLAS_THE_DECEIVER)
        .unwrap();
    let i = ability_index(&s, bolas, "7 damage");
    let s = settle(&activate(&s, P0, bolas, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 13);
    assert_eq!(s.player(P0).hand.len(), 7);
}
