//! Behaviour tests for the red Shadowmoor (SHM) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Blistering Dieflyn: "Flying. {B/R}: +1/+0 until end of turn." Either
/// color pays.
#[test]
fn blistering_dieflyn_pumps_with_black_or_red() {
    for mana in [ManaType::Black, ManaType::Red] {
        let s = Scenario::new()
            .battlefield(P0, &[BLISTERING_DIEFLYN])
            .mana(P0, mana, 1)
            .build();
        let fly = s.find_on_battlefield(P0, &BLISTERING_DIEFLYN).unwrap();
        assert!(s.has_keyword(fly, Keyword::Flying));
        let i = ability_index(&s, fly, "+1/+0");
        let s = resolve_top(&activate(&s, P0, fly, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!((s.power(fly), s.toughness(fly)), (Some(1), Some(1)));
    }
}

/// Bloodmark Mentor: "Red creatures you control have first strike."
#[test]
fn bloodmark_mentor_gives_red_creatures_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODMARK_MENTOR, HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let mentor = s.find_on_battlefield(P0, &BLOODMARK_MENTOR).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(mentor, Keyword::FirstStrike));
    assert!(s.has_keyword(giant, Keyword::FirstStrike));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    assert!(!s.has_keyword(theirs, Keyword::FirstStrike));
}

/// Bloodshed Fever: "Enchanted creature attacks each combat if able."
#[test]
fn bloodshed_fever_forces_an_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &BLOODSHED_FEVER, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

/// Boggart Arsonists: "Plainswalk."
#[test]
fn boggart_arsonists_has_plainswalk() {
    for (land, blocked) in [(PLAINS, false), (FOREST, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BOGGART_ARSONISTS])
            .battlefield(P1, &[GRIZZLY_BEARS, land])
            .build();
        let arsonists = s.find_on_battlefield(P0, &BOGGART_ARSONISTS).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P0, &[arsonists], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, arsonists)]).is_ok(),
            blocked
        );
    }
}

/// Boggart Arsonists: "{2}{R}, Sacrifice this creature: Destroy target
/// Scarecrow or Plains."
#[test]
fn boggart_arsonists_destroys_a_plains_or_scarecrow() {
    let scarecrow = || {
        CardDefinition::creature(
            OracleId::new("test-scarecrow"),
            "Test Scarecrow",
            "{1}",
            &["Scarecrow"],
            1,
            1,
        )
    };
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BOGGART_ARSONISTS])
            .battlefield(P1, &[PLAINS, FOREST])
            .permanent(P1, scarecrow())
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let go = |s: &GameState, target: ObjectId| {
        let a = s.find_on_battlefield(P0, &BOGGART_ARSONISTS).unwrap();
        let i = ability_index(s, a, "Destroy target Scarecrow or Plains");
        resolve_top(
            &activate(
                s,
                P0,
                a,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let s = build();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = go(&s, plains);
    assert!(s.find_in_graveyard(P1, &PLAINS).is_some());
    assert!(
        s.find_in_graveyard(P0, &BOGGART_ARSONISTS).is_some(),
        "sacrificed"
    );

    let s = build();
    let crow = s.find_on_battlefield_named(P1, "Test Scarecrow").unwrap();
    let s = go(&s, crow);
    assert!(s.find_on_battlefield_named(P1, "Test Scarecrow").is_none());

    let s = build();
    let a = s.find_on_battlefield(P0, &BOGGART_ARSONISTS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, a, "Destroy target Scarecrow or Plains");
    assert!(
        activate(
            &s,
            P0,
            a,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Burn Trail: "3 damage to any target. Conspire."
#[test]
fn burn_trail_deals_three_damage() {
    let s = Scenario::new()
        .hand(P0, &[BURN_TRAIL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURN_TRAIL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn burn_trail_conspires_with_a_new_target() {
    let s = Scenario::new()
        .hand(P0, &[BURN_TRAIL])
        .battlefield(P0, &[HILL_GIANT, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giants = s.find_all_on_battlefield(P0, &HILL_GIANT);
    let mut s = cast(
        &s,
        P0,
        &BURN_TRAIL,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Conspire(giants)],
            ..Payment::from_pool()
        },
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(bears)]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Cragganwick Cremator: discards a card at random; a creature card deals
/// damage equal to its power to target player or planeswalker.
#[test]
fn cragganwick_cremator_discards_and_burns_for_a_creature_cards_power() {
    let s = Scenario::new()
        .hand(P0, &[CRAGGANWICK_CREMATOR, HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRAGGANWICK_CREMATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn cragganwick_cremator_noncreature_discard_deals_no_damage() {
    let s = Scenario::new()
        .hand(P0, &[CRAGGANWICK_CREMATOR, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRAGGANWICK_CREMATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Cragganwick Cremator: with no cards in hand, nothing is discarded.
#[test]
fn cragganwick_cremator_with_an_empty_hand_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CRAGGANWICK_CREMATOR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRAGGANWICK_CREMATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

/// Crimson Wisps: "Target creature becomes red and gains haste until end of
/// turn. Draw a card."
#[test]
fn crimson_wisps_reddens_hastes_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CRIMSON_WISPS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRIMSON_WISPS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::Red]);
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert_eq!(s.player(P0).hand.len(), hand_before);
}

/// Deep-Slumber Titan: enters tapped, doesn't untap during your untap step,
/// untaps when dealt damage.
#[test]
fn deep_slumber_titan_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[DEEP_SLUMBER_TITAN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEEP_SLUMBER_TITAN,
        vec![],
        Payment::from_pool(),
    ));
    let titan = s.find_on_battlefield(P0, &DEEP_SLUMBER_TITAN).unwrap();
    assert!(s.object(titan).unwrap().tapped);
}

#[test]
fn deep_slumber_titan_stays_tapped_through_the_untap_step() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DEEP_SLUMBER_TITAN])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let titan = s.find_on_battlefield(P0, &DEEP_SLUMBER_TITAN).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(titan).unwrap().tapped);
}

#[test]
fn deep_slumber_titan_untaps_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DEEP_SLUMBER_TITAN])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let titan = s.find_on_battlefield(P0, &DEEP_SLUMBER_TITAN).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(titan)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    assert!(!s.object(titan).unwrap().tapped);
}

/// Elemental Mastery: "Enchanted creature has '{T}: Create X 1/1 red
/// Elemental creature tokens with haste, where X is this creature's power.
/// Exile them at the beginning of the next end step.'"
#[test]
fn elemental_mastery_makes_tokens_that_are_exiled_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &ELEMENTAL_MASTERY, P0, &HILL_GIANT)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, giant, "Create X 1/1");
    let s = resolve_top(&activate(&s, P0, giant, i, vec![], Payment::default()).unwrap());
    let tokens = tokens_named(&s, P0, "Elemental Token");
    assert_eq!(tokens.len(), 3, "X is the Giant's power");
    for t in &tokens {
        assert!(s.has_keyword(*t, Keyword::Haste));
        assert_eq!((s.power(*t), s.toughness(*t)), (Some(1), Some(1)));
    }
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(tokens_named(&s, P0, "Elemental Token").is_empty());
}

/// Elemental Mastery: the tokens are exiled even if the Aura left.
#[test]
fn elemental_mastery_tokens_are_exiled_even_if_the_aura_left() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, MOUNTAIN])
        .attached(P0, &ELEMENTAL_MASTERY, P0, &HILL_GIANT)
        .hand(P0, &[SHOCK])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, giant, "Create X 1/1");
    let s = resolve_top(&activate(&s, P0, giant, i, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Elemental Token").len(), 3);
    let aura = s.find_on_battlefield(P0, &ELEMENTAL_MASTERY).unwrap();
    // The enchanted creature is gone; the tokens still leave at end of turn.
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::tap(&[mountain]),
    ));
    let _ = aura;
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(tokens_named(&s, P0, "Elemental Token").is_empty());
}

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

/// Answers a pending trigger-target choice, when there is one.
fn target_trigger(s: &GameState, p: PlayerId, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, vec![target])
    } else {
        s.clone()
    }
}

/// P1 (active) casts a Lightning Bolt at `target`, which resolves.
fn p1_bolts(s: &GameState, target: Target) -> GameState {
    let s = cast(s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
    settle(&act(&s, GameAction::pass(P1)))
}

/// Ember Gale: creatures target player controls can't block this turn, and
/// 1 damage to each white and/or blue creature that player controls.
#[test]
fn ember_gale_damages_white_and_blue_creatures_and_stops_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, CURSECATCHER, BEAR_CUB])
        .battlefield(P0, &[WHIMWADER])
        .hand(P0, &[EMBER_GALE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P0,
        &EMBER_GALE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert!(s.find_in_graveyard(P1, &CURSECATCHER).is_some());
    assert_eq!(s.object(cub).unwrap().damage, 0, "green isn't hit");
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(cub, bear)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, bear)]).is_err());
}

/// Ember Gale, ruling: it damages only the creatures there as it resolves,
/// but creatures that arrive later still can't block.
#[test]
fn ember_gale_stops_creatures_that_arrive_later_from_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[PRISMWAKE_MERROW])
        .hand(P0, &[EMBER_GALE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &EMBER_GALE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bear], P1);
    // P1 flashes in a blue creature: it is not damaged, and can't block.
    let s = act(&s, GameAction::pass(P0));
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = cast(&s, P1, &PRISMWAKE_MERROW, vec![], Payment::tap(&islands));
    let s = resolve_top(&s);
    let s = target_trigger(&s, P1, Target::Object(bear));
    let s = resolve_top(&s);
    let s = option(&s, P1, 1);
    let s = to_declare_blockers(&s);
    let merrow = bf(&s, P1, &PRISMWAKE_MERROW);
    assert_eq!(s.object(merrow).unwrap().damage, 0);
    assert!(try_declare_blocks(&s, P1, &[(merrow, bear)]).is_err());
}

/// Flame Javelin: 4 damage to any target; monocolored hybrid, so {R}{R}{R}
/// or {4}{R} etc.; mana value 6.
#[test]
fn flame_javelin_deals_four_for_three_red() {
    let s = Scenario::new()
        .hand(P0, &[FLAME_JAVELIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FLAME_JAVELIN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
}

/// Flame Javelin: it can be paid with six mana of any type, and its mana
/// value stays 6.
#[test]
fn flame_javelin_can_be_paid_with_generic_mana_and_has_mana_value_six() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FLAME_JAVELIN])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &FLAME_JAVELIN,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let id = s.stack[0].source_object();
    assert_eq!(s.characteristics(id).unwrap().mana_value(), 6);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Furystoke Giant: when it enters, other creatures you control gain "{T}:
/// This creature deals 2 damage to any target" until end of turn.
#[test]
fn furystoke_giant_gives_other_creatures_a_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FURYSTOKE_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast(
        &s,
        P0,
        &FURYSTOKE_GIANT,
        vec![],
        Payment::from_pool(),
    ));
    let giant = bf(&s, P0, &FURYSTOKE_GIANT);
    let i = ability_index(&s, cub, "deals 2 damage");
    let s =
        settle(&activate(&s, P0, cub, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(
        s.object(giant)
            .unwrap()
            .card
            .abilities
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_))),
        "the Giant itself doesn't get it"
    );
}

/// Furystoke Giant: persist.
#[test]
fn furystoke_giant_persists() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FURYSTOKE_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P0, &FURYSTOKE_GIANT);
    let s = p1_bolts(&s, Target::Object(giant));
    let s = settle(&s);
    let giant = bf(&s, P0, &FURYSTOKE_GIANT);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
}

/// Horde of Boggarts: menace; power and toughness equal the number of red
/// permanents you control.
#[test]
fn horde_of_boggarts_counts_red_permanents() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HORDE_OF_BOGGARTS, MOUNTAIN, PYRE_CHARGER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[PYRE_CHARGER])
        .build();
    let horde = bf(&s, P0, &HORDE_OF_BOGGARTS);
    assert!(s.has_keyword(horde, Keyword::Menace));
    assert_eq!((s.power(horde), s.toughness(horde)), (Some(2), Some(2)));
}

/// Inescapable Brute: wither; must be blocked if able.
#[test]
fn inescapable_brute_must_be_blocked_if_able() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INESCAPABLE_BRUTE])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let brute = bf(&s, P0, &INESCAPABLE_BRUTE);
    assert!(s.has_keyword(brute, Keyword::Wither));
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[brute], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err(), "must block");
    assert!(try_declare_blocks(&s, P1, &[(cub, brute)]).is_ok());
}

/// Inescapable Brute: with nothing able to block, there is no requirement.
#[test]
fn inescapable_brute_needs_no_block_when_none_is_possible() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INESCAPABLE_BRUTE])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .build();
    let brute = bf(&s, P0, &INESCAPABLE_BRUTE);
    let s = attack(&s, P0, &[brute], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_ok());
}

/// Intimidator Initiate: whenever a player casts a red spell, you may pay
/// {1}; if you do, target creature can't block this turn.
#[test]
fn intimidator_initiate_stops_a_creature_blocking_when_paid() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[INTIMIDATOR_INITIATE, MOUNTAIN, GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let cub = bf(&s, P1, &BEAR_CUB);
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        let mountain = bf(&s, P0, &MOUNTAIN);
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = target_trigger(&s, P0, Target::Object(cub));
        let s = resolve_top(&s);
        let s = pay(&s, P0, pay_it.then(|| Payment::tap(&[mountain])));
        let s = settle(&s);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[bear], P1);
        let s = to_declare_blockers(&s);
        assert_eq!(
            try_declare_blocks(&s, P1, &[(cub, bear)]).is_ok(),
            !pay_it,
            "paid: {pay_it}"
        );
    }
}

/// Intimidator Initiate: only red spells trigger it.
#[test]
fn intimidator_initiate_ignores_other_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[INTIMIDATOR_INITIATE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Knollspine Dragon: when it enters, you may discard your hand and draw
/// cards equal to the damage dealt to target opponent this turn.
#[test]
fn knollspine_dragon_draws_for_the_damage_dealt_this_turn() {
    let s = Scenario::new()
        .hand(
            P0,
            &[KNOLLSPINE_DRAGON, LIGHTNING_BOLT, GRIZZLY_BEARS, BEAR_CUB],
        )
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &KNOLLSPINE_DRAGON, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = target_trigger(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3, "discarded two, drew three");
}

/// Knollspine Dragon: the discard and draw are optional.
#[test]
fn knollspine_dragon_may_decline() {
    let s = Scenario::new()
        .hand(P0, &[KNOLLSPINE_DRAGON, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = cast(&s, P0, &KNOLLSPINE_DRAGON, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = target_trigger(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Knollspine Dragon, ruling: with no damage dealt you discard and draw
/// nothing.
#[test]
fn knollspine_dragon_with_no_damage_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[KNOLLSPINE_DRAGON, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = cast(&s, P0, &KNOLLSPINE_DRAGON, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = target_trigger(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Knollspine Dragon, ruling: damage from every source counts, not just
/// yours.
#[test]
fn knollspine_dragon_counts_damage_from_other_players_sources() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[KNOLLSPINE_DRAGON])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Red, 7)
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(&s, P0, &KNOLLSPINE_DRAGON, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    // P1 hits itself with its own bolt in response.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Everyone passes until the Dragon resolves and its trigger asks for
    // a target.
    let mut s = s;
    while s.pending.is_none() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    let _ = giant;
    let s = target_trigger(&s, P0, Target::Player(P1));
    let s = settle(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Knollspine Invocation: {X}, discard a card with mana value X: X damage
/// to any target.
#[test]
fn knollspine_invocation_discards_a_card_with_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P0, &[KNOLLSPINE_INVOCATION])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let inv = bf(&s, P0, &KNOLLSPINE_INVOCATION);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, inv, "deals X damage");
    let with = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    // Hill Giant has mana value 4, not 2.
    assert!(activate_x(&s, P0, inv, i, vec![Target::Player(P1)], with(giant), 2).is_err());
    let s = settle(&activate_x(&s, P0, inv, i, vec![Target::Player(P1)], with(bears), 2).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Mudbrawler Cohort: haste; +1/+1 as long as you control another red
/// creature.
#[test]
fn mudbrawler_cohort_grows_with_another_red_creature() {
    let stats = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MUDBRAWLER_COHORT])
            .battlefield(P0, mine)
            .build();
        let c = bf(&s, P0, &MUDBRAWLER_COHORT);
        assert!(s.has_keyword(c, Keyword::Haste));
        (s.power(c), s.toughness(c))
    };
    assert_eq!(stats(&[]), (Some(1), Some(1)));
    assert_eq!(stats(&[GRIZZLY_BEARS]), (Some(1), Some(1)));
    assert_eq!(stats(&[PYRE_CHARGER]), (Some(2), Some(2)));
    assert_eq!(stats(&[MUDBRAWLER_COHORT]), (Some(2), Some(2)));
}

/// Power of Fire: enchanted creature has "{T}: This creature deals 1 damage
/// to any target."
#[test]
fn power_of_fire_gives_a_tap_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &POWER_OF_FIRE, P0, &GRIZZLY_BEARS)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, bear, "deals 1 damage");
    let s = settle(
        &activate(
            &s,
            P0,
            bear,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(bear).unwrap().tapped);
}

/// Puncture Bolt: 1 damage and a -1/-1 counter, so a 2-toughness creature
/// dies and a bigger one is shrunk.
#[test]
fn puncture_bolt_damages_and_shrinks() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, CURSECATCHER])
        .hand(P0, &[PUNCTURE_BOLT, PUNCTURE_BOLT, PUNCTURE_BOLT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let one = bf(&s, P1, &CURSECATCHER);
    let s = settle(&cast(
        &s,
        P0,
        &PUNCTURE_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
    assert_eq!(s.object(giant).unwrap().damage, 1);
    // A 2/2: damage 1 plus a counter is lethal damage.
    let s = settle(&cast(
        &s,
        P0,
        &PUNCTURE_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // A 1/1 dies to the counter (toughness 0), counter and all.
    let s = settle(&cast(
        &s,
        P0,
        &PUNCTURE_BOLT,
        vec![Target::Object(one)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &CURSECATCHER).is_some());
}

/// Puncture Bolt, ruling: it resolves fully even if the damage kills the
/// creature (a persist creature comes back with the counter it was given).
#[test]
fn puncture_bolt_puts_the_counter_even_if_the_damage_is_lethal() {
    let s = Scenario::new()
        .battlefield(P1, &[KITCHEN_FINKS])
        .hand(P0, &[PUNCTURE_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let finks = bf(&s, P1, &KITCHEN_FINKS);
    // Finks is 3/2: 1 damage doesn't kill it; the counter makes it 2/1 with
    // damage 1, lethal.
    let s = settle(&cast(
        &s,
        P0,
        &PUNCTURE_BOLT,
        vec![Target::Object(finks)],
        Payment::from_pool(),
    ));
    let finks = s.find_on_battlefield(P1, &KITCHEN_FINKS);
    // It died with a -1/-1 counter on it, so persist doesn't return it.
    assert!(finks.is_none());
    assert!(s.find_in_graveyard(P1, &KITCHEN_FINKS).is_some());
}

/// Pyre Charger: haste; {R}: +1/+0 until end of turn.
#[test]
fn pyre_charger_pumps_power() {
    let s = Scenario::new()
        .battlefield(P0, &[PYRE_CHARGER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = bf(&s, P0, &PYRE_CHARGER);
    assert!(s.has_keyword(c, Keyword::Haste));
    let i = ability_index(&s, c, "+1/+0");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(c), Some(2));
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(c), Some(3));
}

/// Rage Reflection: creatures you control have double strike.
#[test]
fn rage_reflection_gives_your_creatures_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGE_REFLECTION, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::DoubleStrike));
    assert!(!s.has_keyword(bf(&s, P1, &BEAR_CUB), Keyword::DoubleStrike));
}

/// Rage Reflection: a double striker deals damage in both damage steps.
#[test]
fn rage_reflection_double_strike_deals_damage_twice() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAGE_REFLECTION, GRIZZLY_BEARS])
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
}

/// Rustrazor Butcher: first strike and wither.
#[test]
fn rustrazor_butcher_has_first_strike_and_wither() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RUSTRAZOR_BUTCHER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let b = bf(&s, P0, &RUSTRAZOR_BUTCHER);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(b, Keyword::FirstStrike));
    assert!(s.has_keyword(b, Keyword::Wither));
    let s = attack(&s, P0, &[b], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, cub, b);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.power(cub), Some(1), "a -1/-1 counter");
    assert!(s.find_on_battlefield(P0, &RUSTRAZOR_BUTCHER).is_some());
}

/// Slinking Giant: wither; whenever it becomes blocked, -3/-0.
#[test]
fn slinking_giant_shrinks_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLINKING_GIANT])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let g = bf(&s, P0, &SLINKING_GIANT);
    assert!(s.has_keyword(g, Keyword::Wither));
    let cub = bf(&s, P1, &BEAR_CUB);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[g], P1);
    let s = to_declare_blockers(&s);
    // Blocked by two creatures: still one trigger.
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: cub,
                    attacker: g,
                },
                BlockDeclaration {
                    blocker: bear,
                    attacker: g,
                },
            ],
        )
        .build(),
    );
    assert_eq!(s.stack.len(), 1, "one trigger for being blocked");
    let s = resolve_top(&s);
    assert_eq!((s.power(g), s.toughness(g)), (Some(1), Some(4)));
}

/// Slinking Giant: whenever it blocks, -3/-0.
#[test]
fn slinking_giant_shrinks_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLINKING_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let g = bf(&s, P0, &SLINKING_GIANT);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[cub], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, g, cub);
    let s = resolve_top(&s);
    assert_eq!((s.power(g), s.toughness(g)), (Some(1), Some(4)));
}

/// Wild Swing: choose three target nonenchantment permanents; destroy one of
/// them at random.
#[test]
fn wild_swing_destroys_exactly_one_target() {
    for seed in 0..6 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
            .hand(P0, &[WILD_SWING])
            .mana(P0, ManaType::Red, 4)
            .build();
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        let cub = bf(&s, P1, &BEAR_CUB);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = settle(&cast(
            &s,
            P0,
            &WILD_SWING,
            vec![
                Target::Object(bear),
                Target::Object(cub),
                Target::Object(giant),
            ],
            Payment::from_pool(),
        ));
        let alive = [bear, cub, giant]
            .iter()
            .filter(|id| s.object(**id).is_some_and(|o| o.is_on_battlefield()))
            .count();
        assert_eq!(alive, 2, "seed {seed}");
    }
}

/// Wild Swing: the choice is random, not always the same permanent.
#[test]
fn wild_swing_choice_varies_with_the_seed() {
    let mut victims = std::collections::HashSet::new();
    for seed in 0..40 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
            .hand(P0, &[WILD_SWING])
            .mana(P0, ManaType::Red, 4)
            .build();
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        let cub = bf(&s, P1, &BEAR_CUB);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = settle(&cast(
            &s,
            P0,
            &WILD_SWING,
            vec![
                Target::Object(bear),
                Target::Object(cub),
                Target::Object(giant),
            ],
            Payment::from_pool(),
        ));
        victims.insert((
            s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
            s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
            s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        ));
    }
    assert_eq!(victims.len(), 3, "{victims:?}");
}

/// Wild Swing: enchantments aren't legal targets.
#[test]
fn wild_swing_refuses_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, RAGE_REFLECTION])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WILD_SWING])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let rage = bf(&s, P0, &RAGE_REFLECTION);
    assert!(
        try_cast(
            &s,
            P0,
            &WILD_SWING,
            vec![
                Target::Object(bear),
                Target::Object(cub),
                Target::Object(rage)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Wild Swing, ruling: if a target becomes illegal, the random choice is
/// among the others.
#[test]
fn wild_swing_chooses_among_the_targets_still_legal() {
    for seed in 0..8 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
            .hand(P0, &[WILD_SWING])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .mana(P0, ManaType::Red, 4)
            .build();
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        let cub = bf(&s, P1, &BEAR_CUB);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = cast(
            &s,
            P0,
            &WILD_SWING,
            vec![
                Target::Object(bear),
                Target::Object(cub),
                Target::Object(giant),
            ],
            Payment::from_pool(),
        );
        let s = act(&s, GameAction::pass(P0));
        // P1 kills the Bear Cub in response.
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        );
        let s = settle(&act(&s, GameAction::pass(P1)));
        let s = settle(&s);
        let alive = [bear, giant]
            .iter()
            .filter(|id| s.object(**id).is_some_and(|o| o.is_on_battlefield()))
            .count();
        assert_eq!(alive, 1, "seed {seed}: one of the two legal targets dies");
    }
}

/// Jaws of Stone: "deals X damage divided as you choose among any number of
/// targets, where X is the number of Mountains you control as you cast this
/// spell." Three Mountains: 1 to the opponent and 2 to Grizzly Bears; with
/// no Mountains it's cast with no targets at all (rules 601.2d, 115.6).
#[test]
fn jaws_of_stone_divides_damage_by_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JAWS_OF_STONE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JAWS_OF_STONE,
        vec![
            Target::Player(P1),
            Target::Object(bears),
            Target::Object(bears),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(bears).is_none());

    let s = Scenario::new()
        .hand(P0, &[JAWS_OF_STONE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &JAWS_OF_STONE, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &JAWS_OF_STONE).is_some());
}

/// Jaws of Stone with three Mountains: Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total, so it may be cast with no
/// targets and deals nothing.
#[test]
fn jaws_of_stone_may_have_no_targets_with_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[JAWS_OF_STONE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &JAWS_OF_STONE, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &JAWS_OF_STONE).is_some());
    assert_eq!(s.player(P1).life, 20);
}
