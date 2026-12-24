//! Behaviour tests for the blue Lorwyn (LRW) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn merfolk(name: &str) -> CardDefinition {
    CardDefinition::creature_token(name, &[Color::Blue], &["Merfolk"], 1, 1)
}

/// Aethersnipe: "When this creature enters, return target nonland permanent
/// to its owner's hand. Evoke {1}{U}{U}"
#[test]
fn aethersnipe_bounces_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[AETHERSNIPE])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &AETHERSNIPE, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a land"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &AETHERSNIPE).is_some());
}

#[test]
fn aethersnipe_evoked_bounces_and_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[AETHERSNIPE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &AETHERSNIPE, vec![], payment));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &AETHERSNIPE).is_some());
}

/// Aethersnipe ruling: it can target itself if it's the only nonland
/// permanent.
#[test]
fn aethersnipe_alone_returns_itself() {
    let s = Scenario::new()
        .hand(P0, &[AETHERSNIPE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &AETHERSNIPE, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        let me = s.find_on_battlefield(P0, &AETHERSNIPE).unwrap();
        choose_targets(&s, P0, vec![Target::Object(me)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &AETHERSNIPE).is_some());
}

/// Amoeboid Changeling: changeling, and two {T} abilities that give or take
/// away all creature types.
#[test]
fn amoeboid_changeling_gives_and_removes_creature_types() {
    let s = Scenario::new()
        .battlefield(P0, &[AMOEBOID_CHANGELING, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let a = s.find_on_battlefield(P0, &AMOEBOID_CHANGELING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        s.characteristics(a).unwrap().has_subtype("Elf"),
        "changeling"
    );
    let gain = ability_index(&s, a, "gains all creature types");
    let s1 = resolve_top(
        &activate(
            &s,
            P0,
            a,
            gain,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s1.characteristics(bears).unwrap().has_subtype("Elf"));
    let lose = ability_index(&s, a, "loses all creature types");
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            a,
            lose,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s2.characteristics(bears).unwrap().has_subtype("Bear"));
}

/// Aquitect's Will: "Put a flood counter on target land. That land is an
/// Island in addition to its other types for as long as it has a flood
/// counter on it. If you control a Merfolk, draw a card."
#[test]
fn aquitects_will_floods_a_land() {
    let s = Scenario::new()
        .hand(P0, &[AQUITECTS_WILL])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AQUITECTS_WILL,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(forest)
            .unwrap()
            .counter(&CounterKind::Named("flood".to_string())),
        1
    );
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Island") && c.has_subtype("Forest"));
    assert_eq!(
        s.player(P0).hand.len(),
        hand_before - 1,
        "no Merfolk, no card"
    );
}

#[test]
fn aquitects_will_draws_with_a_merfolk() {
    let s = Scenario::new()
        .hand(P0, &[AQUITECTS_WILL])
        .battlefield(P0, &[FOREST])
        .permanent(P0, merfolk("Merfolk Token"))
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AQUITECTS_WILL,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
}

/// Benthicore: two Merfolk Wizard tokens, and "Tap two untapped Merfolk you
/// control: Untap this creature. It gains shroud until end of turn."
#[test]
fn benthicore_makes_tokens_and_untaps_by_tapping_merfolk() {
    let s = Scenario::new()
        .hand(P0, &[BENTHICORE])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &BENTHICORE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Merfolk Wizard Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    let b = s.find_on_battlefield(P0, &BENTHICORE).unwrap();
    // Benthicore was tapped by an effect.
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BENTHICORE])
        .permanent(P0, merfolk("One"))
        .permanent(P0, merfolk("Two"))
        .build();
    let b2 = s.find_on_battlefield(P0, &BENTHICORE).unwrap();
    let i = ability_index(&s, b2, "Untap this creature");
    let one = s.find_on_battlefield_named(P0, "One").unwrap();
    let two = s.find_on_battlefield_named(P0, "Two").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            b2,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![one, two])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(!s.object(b2).unwrap().tapped);
    assert!(s.has_keyword(b2, Keyword::Shroud));
    let _ = b;
}

/// Cryptic Command: choose two different modes.
fn cast_cryptic(
    s: &GameState,
    targets: Vec<Target>,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &CRYPTIC_COMMAND).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn cryptic_command_counters_a_spell_and_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[CRYPTIC_COMMAND])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::tap(&forests));
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast_cryptic(&s, vec![Target::Object(spell)], vec![0, 3]).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
}

#[test]
fn cryptic_command_bounces_and_taps_opposing_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CRYPTIC_COMMAND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_cryptic(&s, vec![Target::Object(giant)], vec![1, 2]).unwrap());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.object(air).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped, "only your opponents'");
}

#[test]
fn cryptic_command_needs_exactly_two_different_modes() {
    let s = Scenario::new()
        .hand(P0, &[CRYPTIC_COMMAND])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    assert!(cast_cryptic(&s, vec![], vec![3]).is_err());
    assert!(cast_cryptic(&s, vec![], vec![3, 3]).is_err());
    assert!(cast_cryptic(&s, vec![], vec![2, 3]).is_ok());
}

/// Deeptread Merrow: "{U}: This creature gains islandwalk until end of turn."
#[test]
fn deeptread_merrow_gains_islandwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPTREAD_MERROW])
        .battlefield(P1, &[ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let m = s.find_on_battlefield(P0, &DEEPTREAD_MERROW).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(m, Keyword::Islandwalk));
    let i = ability_index(&s, m, "gains islandwalk");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(m, Keyword::Islandwalk));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[m], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, m)]).is_err());
}

/// Drowner of Secrets: "Tap an untapped Merfolk you control: Target player
/// mills a card."
#[test]
fn drowner_of_secrets_mills_by_tapping_a_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[DROWNER_OF_SECRETS])
        .permanent(P0, merfolk("Helper"))
        .library(P1, &[FOREST, ISLAND, SWAMP])
        .build();
    let d = s.find_on_battlefield(P0, &DROWNER_OF_SECRETS).unwrap();
    let helper = s.find_on_battlefield_named(P0, "Helper").unwrap();
    let i = ability_index(&s, d, "mills a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![helper])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert!(s.object(helper).unwrap().tapped);
}

/// Ego Erasure: "Changeling. Creatures target player controls get -2/-0 and
/// lose all creature types until end of turn."
#[test]
fn ego_erasure_shrinks_and_removes_creature_types() {
    let s = Scenario::new()
        .hand(P0, &[EGO_ERASURE])
        .battlefield(P1, &[WIZENED_CENN, HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cenn = s.find_on_battlefield(P1, &WIZENED_CENN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &EGO_ERASURE).unwrap();
    assert!(
        s.characteristics(card)
            .unwrap()
            .types
            .contains(&CardType::Kindred)
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EGO_ERASURE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(1));
    assert_eq!(s.power(cenn), Some(0));
    assert!(!s.characteristics(cenn).unwrap().has_subtype("Kithkin"));
    assert_eq!(s.power(bears), Some(2), "not yours");
}

/// Ethereal Whiskergill: "Flying. This creature can't attack unless defending
/// player controls an Island."
#[test]
fn ethereal_whiskergill_needs_an_island_to_attack() {
    for (land, can) in [(ISLAND, true), (FOREST, false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ETHEREAL_WHISKERGILL])
            .battlefield(P1, &[land])
            .build();
        let w = s.find_on_battlefield(P0, &ETHEREAL_WHISKERGILL).unwrap();
        assert!(s.has_keyword(w, Keyword::Flying));
        assert_eq!(try_declare_attack(&s, P0, &[w], P1).is_ok(), can);
    }
}

/// Faerie Harbinger: "Flash. Flying. When this creature enters, you may
/// search your library for a Faerie card, reveal it, then shuffle and put
/// that card on top."
#[test]
fn faerie_harbinger_tutors_a_faerie_to_the_top() {
    for search in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[FAERIE_HARBINGER])
            .library(P0, &[FOREST, WASP_LANCER, ISLAND, SWAMP])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let lancer = find_in_library(&s, P0, &WASP_LANCER).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FAERIE_HARBINGER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(search));
        let s = if search {
            choose(&s, P0, vec![lancer])
        } else {
            s
        };
        if search {
            let top = *s.player(P0).library.first().unwrap();
            assert_eq!(s.object(top).unwrap().card.oracle_id, Some(WASP_LANCER));
        }
        let h = s.find_on_battlefield(P0, &FAERIE_HARBINGER).unwrap();
        assert!(s.has_keyword(h, Keyword::Flash) && s.has_keyword(h, Keyword::Flying));
    }
}

/// Faerie Trickery: "Counter target non-Faerie spell. If that spell is
/// countered this way, exile it instead of putting it into its owner's
/// graveyard."
#[test]
fn faerie_trickery_exiles_a_non_faerie_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS, BRIARBERRY_COHORT])
        .battlefield(P1, &[FOREST, FOREST, ISLAND, ISLAND])
        .hand(P0, &[FAERIE_TRICKERY])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::tap(&forests));
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAERIE_TRICKERY,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(!exiled_owned_by(&s, P1).is_empty());

    // A Faerie spell isn't a legal target.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BRIARBERRY_COHORT])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[FAERIE_TRICKERY])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let islands2 = s.find_all_on_battlefield(P1, &ISLAND);
    let s = cast(&s, P1, &BRIARBERRY_COHORT, vec![], Payment::tap(&islands2));
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &FAERIE_TRICKERY,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
    let _ = islands;
}

/// Fallowsage: "Whenever this creature becomes tapped, you may draw a card."
#[test]
fn fallowsage_may_draw_when_tapped() {
    for yes in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FALLOWSAGE])
            .unknown_library(P0, 3)
            .build();
        let f = s.find_on_battlefield(P0, &FALLOWSAGE).unwrap();
        let hand_before = s.player(P0).hand.len();
        let s = attack(&s, P0, &[f], P1);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(yes));
        assert_eq!(s.player(P0).hand.len(), hand_before + usize::from(yes));
    }
}

/// Familiar's Ruse: "As an additional cost to cast this spell, return a
/// creature you control to its owner's hand. Counter target spell."
#[test]
fn familiars_ruse_returns_a_creature_to_counter_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[FAMILIARS_RUSE])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::tap(&forests));
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let ruse = s.find_in_hand(P0, &FAMILIARS_RUSE).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            ruse,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err(),
        "the creature must be returned"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            ruse,
            vec![Target::Object(spell)],
            Payment {
                additional: vec![AdditionalCost::Return(giant)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Fathom Trawl: reveal until three nonland cards, put them in your hand and
/// the rest on the bottom in any order.
#[test]
fn fathom_trawl_takes_three_nonland_cards() {
    let s = Scenario::new()
        .hand(P0, &[FATHOM_TRAWL])
        .library(
            P0,
            &[
                FOREST,
                SHOCK,
                ISLAND,
                GRIZZLY_BEARS,
                FOREST,
                LIGHTNING_BOLT,
                SWAMP,
                SHOCK,
            ],
        )
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &FATHOM_TRAWL, vec![], Payment::from_pool()));
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards.clone()),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        5,
        "three lands bottomed, two untouched"
    );
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(SWAMP));
}

#[test]
fn fathom_trawl_with_too_few_nonland_cards_takes_what_there_is() {
    let s = Scenario::new()
        .hand(P0, &[FATHOM_TRAWL])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &FATHOM_TRAWL, vec![], Payment::from_pool()));
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards.clone()),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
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
fn answer_targets(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Forced Fruition: whenever an opponent casts a spell, that player draws
/// seven cards.
#[test]
fn forced_fruition_makes_opponents_draw_seven() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FORCED_FRUITION])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P1, 20)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&act(&s, GameAction::pass(P1)));
    assert_eq!(s.player(P1).hand.len(), 7);
    assert_eq!(
        s.player(P0).hand.len(),
        0,
        "the enchantment's controller doesn't draw"
    );
}

/// Forced Fruition: your own spells don't trigger it.
#[test]
fn forced_fruition_ignores_your_own_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[FORCED_FRUITION])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 20)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Glen Elendra Pranksters: whenever you cast a spell during an opponent's
/// turn, you may return target creature you control to its owner's hand.
#[test]
fn glen_elendra_pranksters_bounces_on_an_opponents_turn() {
    for bounce in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GLEN_ELENDRA_PRANKSTERS, GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let bear = bf(&s, P0, &GRIZZLY_BEARS);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(bounce));
        assert_eq!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some(), bounce);
    }
}

/// Glen Elendra Pranksters: not on your own turn.
#[test]
fn glen_elendra_pranksters_ignores_your_own_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GLEN_ELENDRA_PRANKSTERS, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Glimmerdust Nap: enchant tapped creature; it doesn't untap.
#[test]
fn glimmerdust_nap_enchants_only_a_tapped_creature_and_keeps_it_tapped() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GLIMMERDUST_NAP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &GLIMMERDUST_NAP,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "untapped"
    );
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::End)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &GLIMMERDUST_NAP, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear2 = bf(&s, P1, &GRIZZLY_BEARS);
    let giant2 = bf(&s, P1, &HILL_GIANT);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(bear2).unwrap().tapped, "enchanted: stays tapped");
    assert!(!s.object(giant2).unwrap().tapped, "unenchanted: untapped");
}

/// Glimmerdust Nap, ruling: if the enchanted creature becomes untapped, the
/// Aura is put into the graveyard.
#[test]
fn glimmerdust_nap_falls_off_an_untapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .attached(P0, &GLIMMERDUST_NAP, P1, &GRIZZLY_BEARS)
        .hand(P0, &[PESTERMITE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &PESTERMITE, vec![], Payment::from_pool()));
    let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(!s.object(bear).unwrap().tapped);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P0, &GLIMMERDUST_NAP).is_some());
}

/// Inkfathom Divers: islandwalk; look at the top four cards and put them back
/// in any order.
#[test]
fn inkfathom_divers_reorders_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[INKFATHOM_DIVERS])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SHOCK, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INKFATHOM_DIVERS,
        vec![],
        Payment::from_pool(),
    )));
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected an order-cards decision, got {other:?}"),
    };
    assert_eq!(cards.len(), 4);
    let mut reversed = cards.clone();
    reversed.reverse();
    let s = choose(&s, P0, reversed.clone());
    assert_eq!(s.player(P0).library[..4], reversed[..]);
    assert!(s.has_keyword(bf(&s, P0, &INKFATHOM_DIVERS), Keyword::Islandwalk));
}

/// Merrow Commerce: at the beginning of your end step, untap all Merfolk
/// you control.
#[test]
fn merrow_commerce_untaps_merfolk_at_your_end_step() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[MERROW_COMMERCE])
        .battlefield_tapped(P0, &[CURSECATCHER, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[CURSECATCHER])
        .build();
    let merfolk = bf(&s, P0, &CURSECATCHER);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &CURSECATCHER);
    assert!(
        s.characteristics(bf(&s, P0, &MERROW_COMMERCE))
            .unwrap()
            .has_subtype("Merfolk")
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(!s.object(merfolk).unwrap().tapped);
    assert!(s.object(bear).unwrap().tapped, "not a Merfolk");
    assert!(s.object(theirs).unwrap().tapped, "not yours");
}

/// Merrow Harbinger: islandwalk; search for a Merfolk card and put it on top.
#[test]
fn merrow_harbinger_puts_a_merfolk_on_top() {
    let s = Scenario::new()
        .hand(P0, &[MERROW_HARBINGER])
        .library(P0, &[FOREST, CURSECATCHER, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERROW_HARBINGER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    let s = choose(&s, P0, candidates);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Cursecatcher");
}

/// Merrow Reejerey: other Merfolk creatures you control get +1/+1; whenever
/// you cast a Merfolk spell, you may tap or untap target permanent.
#[test]
fn merrow_reejerey_buffs_merfolk_and_taps_or_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[MERROW_REEJEREY, CURSECATCHER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[STONYBROOK_ANGLER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let catcher = bf(&s, P0, &CURSECATCHER);
    assert_eq!(stats(&s, catcher), (Some(2), Some(2)));
    assert_eq!(stats(&s, bf(&s, P0, &GRIZZLY_BEARS)), (Some(2), Some(2)));
    assert_eq!(stats(&s, bf(&s, P0, &MERROW_REEJEREY)), (Some(2), Some(2)));
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &STONYBROOK_ANGLER, vec![], Payment::from_pool());
    let s = answer_targets(&s, P0, vec![Target::Object(theirs)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert!(s.object(theirs).unwrap().tapped);
}

/// Mulldrifter: flying; draw two cards when it enters.
#[test]
fn mulldrifter_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[MULLDRIFTER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = settle(&cast(&s, P0, &MULLDRIFTER, vec![], Payment::from_pool()));
    let m = bf(&s, P0, &MULLDRIFTER);
    assert!(s.has_keyword(m, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Mulldrifter: evoke {2}{U}: it draws two and is sacrificed.
#[test]
fn mulldrifter_evoked_draws_and_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[MULLDRIFTER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &MULLDRIFTER,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Evoke),
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    let s = pass_until_decision(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &MULLDRIFTER).is_some());
}

/// Pestermite: flash, flying; when it enters, you may tap or untap target
/// permanent.
#[test]
fn pestermite_taps_or_untaps_a_permanent() {
    for (choice, tapped) in [(0usize, true), (1, false)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[HILL_GIANT])
            .hand(P0, &[PESTERMITE])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let target = if tapped {
            bf(&s, P1, &GRIZZLY_BEARS)
        } else {
            bf(&s, P1, &HILL_GIANT)
        };
        let s = act(&s, GameAction::pass(P1));
        let s = resolve_top(&cast(&s, P0, &PESTERMITE, vec![], Payment::from_pool()));
        let s = answer_targets(&s, P0, vec![Target::Object(target)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, 1);
        let s = option(&s, P0, choice);
        assert_eq!(s.object(target).unwrap().tapped, tapped);
    }
}

/// Protective Bubble: enchanted creature can't be blocked and has shroud.
#[test]
fn protective_bubble_makes_a_creature_unblockable_and_untargetable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &PROTECTIVE_BUBBLE, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Shroud));
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(cub, bear)]).is_err());
}

/// Scion of Oona: flash, flying; other Faerie creatures you control get
/// +1/+1; other Faeries you control have shroud.
#[test]
fn scion_of_oona_buffs_and_protects_other_faeries() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_OONA, GLEN_ELENDRA_PRANKSTERS, GRIZZLY_BEARS])
        .battlefield(P1, &[SENTINELS_OF_GLEN_ELENDRA])
        .build();
    let scion = bf(&s, P0, &SCION_OF_OONA);
    let pranksters = bf(&s, P0, &GLEN_ELENDRA_PRANKSTERS);
    assert_eq!(stats(&s, pranksters), (Some(2), Some(4)));
    assert!(s.has_keyword(pranksters, Keyword::Shroud));
    assert!(!s.has_keyword(scion, Keyword::Shroud), "other Faeries only");
    assert_eq!(stats(&s, scion), (Some(1), Some(1)));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Shroud));
    let theirs = bf(&s, P1, &SENTINELS_OF_GLEN_ELENDRA);
    assert_eq!(stats(&s, theirs), (Some(2), Some(3)), "not yours");
}

/// Sentinels of Glen Elendra: flash and flying.
#[test]
fn sentinels_of_glen_elendra_has_flash_and_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SENTINELS_OF_GLEN_ELENDRA])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &SENTINELS_OF_GLEN_ELENDRA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bf(&s, P0, &SENTINELS_OF_GLEN_ELENDRA), Keyword::Flying));
}

/// Shapesharer: {2}{U}: target Shapeshifter becomes a copy of target creature
/// until your next turn.
#[test]
fn shapesharer_copies_a_creature_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAPESHARER])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let me = bf(&s, P0, &SHAPESHARER);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        s.characteristics(me).unwrap().has_subtype("Goblin"),
        "changeling"
    );
    let i = ability_index(&s, me, "becomes a copy of target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(me), Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(me).unwrap().card.name, "Hill Giant");
    assert_eq!(stats(&s, me), (Some(3), Some(3)));
    // Still a copy through the opponent's turn.
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(s.object(me).unwrap().card.name, "Hill Giant");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.object(me).unwrap().card.name, "Shapesharer");
}

/// Shapesharer: it may target a different Shapeshifter, and needs one.
#[test]
fn shapesharer_needs_a_shapeshifter_target() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAPESHARER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let me = bf(&s, P0, &SHAPESHARER);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, me, "becomes a copy of target creature");
    assert!(
        activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(bear), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Silvergill Douser: {T}: target creature gets -X/-0, X the number of
/// Merfolk and/or Faeries you control (a Merfolk Faerie counts once).
#[test]
fn silvergill_douser_counts_merfolk_and_faeries_once_each() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SILVERGILL_DOUSER,
                GLEN_ELENDRA_PRANKSTERS,
                TURTLESHELL_CHANGELING,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let d = bf(&s, P0, &SILVERGILL_DOUSER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, d, "number of Merfolk and/or Faeries");
    let s = settle(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    // Douser, Pranksters, and the changeling (both): three.
    assert_eq!(s.power(giant), Some(0));
}

/// Sower of Temptation: when it enters, gain control of target creature for
/// as long as it remains on the battlefield.
#[test]
fn sower_of_temptation_steals_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SOWER_OF_TEMPTATION])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOWER_OF_TEMPTATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert_eq!(s.object(giant).unwrap().controller, P0);
    let sower = bf(&s, P0, &SOWER_OF_TEMPTATION);
    // The Sower dies: control returns.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(sower)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&act(&s, GameAction::pass(P1)));
    assert!(s.find_in_graveyard(P0, &SOWER_OF_TEMPTATION).is_some());
    assert_eq!(s.object(giant).unwrap().controller, P1);
}

/// Spellstutter Sprite: flash, flying; when it enters, counter target spell
/// with mana value X or less, X the number of Faeries you control.
#[test]
fn spellstutter_sprite_counters_a_cheap_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, HILL_GIANT])
        .hand(P0, &[SPELLSTUTTER_SPRITE])
        .mana(P1, ManaType::Red, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    // X is 1 (the Sprite itself): the 4-mana Hill Giant isn't a legal target.
    let s = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let giant = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELLSTUTTER_SPRITE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        choose_targets_try(&s, P0, Target::Object(giant)).is_err(),
        "mana value 4 > 1"
    );
}

fn choose_targets_try(s: &GameState, p: PlayerId, t: Target) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: p,
            targets: vec![t],
        },
        &ApplyFlags::NONE,
    )
}

/// Spellstutter Sprite: it counts Faeries, itself included.
#[test]
fn spellstutter_sprite_counts_your_faeries() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SENTINELS_OF_GLEN_ELENDRA])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[SPELLSTUTTER_SPRITE])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELLSTUTTER_SPRITE,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = pass_until_decision(&s);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Stonybrook Angler: {1}{U}, {T}: you may tap or untap target creature.
#[test]
fn stonybrook_angler_taps_or_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[STONYBROOK_ANGLER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let a = bf(&s, P0, &STONYBROOK_ANGLER);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, a, "tap or untap");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            a,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert!(s.object(bear).unwrap().tapped);
}

/// Streambed Aquitects: {T}: target Merfolk creature gets +1/+1 and gains
/// islandwalk; {T}: target land becomes an Island until end of turn.
#[test]
fn streambed_aquitects_pumps_a_merfolk_and_makes_an_island() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                STREAMBED_AQUITECTS,
                STREAMBED_AQUITECTS,
                CURSECATCHER,
                FOREST,
            ],
        )
        .build();
    let aq = s.find_all_on_battlefield(P0, &STREAMBED_AQUITECTS);
    let catcher = bf(&s, P0, &CURSECATCHER);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, aq[0], "gains islandwalk");
    let s = settle(
        &activate(
            &s,
            P0,
            aq[0],
            i,
            vec![Target::Object(catcher)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, catcher), (Some(2), Some(2)));
    assert!(s.has_keyword(catcher, Keyword::Islandwalk));
    let j = ability_index(&s, aq[1], "becomes an Island");
    let s = settle(
        &activate(
            &s,
            P0,
            aq[1],
            j,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Island") && !c.has_subtype("Forest"));
}

/// Streambed Aquitects: only a Merfolk creature for the first ability.
#[test]
fn streambed_aquitects_refuses_a_non_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[STREAMBED_AQUITECTS, GRIZZLY_BEARS])
        .build();
    let aq = bf(&s, P0, &STREAMBED_AQUITECTS);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, aq, "gains islandwalk");
    assert!(
        activate(
            &s,
            P0,
            aq,
            i,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
}

/// Surgespanner: whenever it becomes tapped, you may pay {1}{U}; if you do,
/// return target permanent to its owner's hand.
#[test]
fn surgespanner_bounces_a_permanent_when_it_taps() {
    for pay_it in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SURGESPANNER, ISLAND, ISLAND])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let sp = bf(&s, P0, &SURGESPANNER);
        let bear = bf(&s, P1, &GRIZZLY_BEARS);
        let islands = s.find_all_on_battlefield(P0, &ISLAND);
        let s = attack(&s, P0, &[sp], P1);
        let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pay_it.then(|| Payment::tap(&islands)));
        assert_eq!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(), pay_it);
    }
}

/// Tideshaper Mystic: {T}: target land becomes the basic land type of your
/// choice until end of turn; only during your turn.
#[test]
fn tideshaper_mystic_changes_a_lands_type() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDESHAPER_MYSTIC, FOREST])
        .build();
    let m = bf(&s, P0, &TIDESHAPER_MYSTIC);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, m, "basic land type");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = name(&s, P0, "Swamp");
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Swamp") && !c.has_subtype("Forest"));
}

/// Tideshaper Mystic: not on an opponent's turn.
#[test]
fn tideshaper_mystic_only_works_on_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TIDESHAPER_MYSTIC, FOREST])
        .build();
    let m = bf(&s, P0, &TIDESHAPER_MYSTIC);
    let forest = bf(&s, P0, &FOREST);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, m, "basic land type");
    assert!(
        activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err()
    );
}

/// Turtleshell Changeling: {1}{U}: switch power and toughness until end of
/// turn (twice returns it).
#[test]
fn turtleshell_changeling_switches_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[TURTLESHELL_CHANGELING])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let t = bf(&s, P0, &TURTLESHELL_CHANGELING);
    let i = ability_index(&s, t, "Switch this creature");
    assert_eq!(stats(&s, t), (Some(1), Some(4)));
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, t), (Some(4), Some(1)));
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, t), (Some(1), Some(4)));
}

/// Turtleshell Changeling, ruling: the switch applies after other effects.
#[test]
fn turtleshell_changeling_switches_after_modifiers() {
    let s = Scenario::new()
        .battlefield(P0, &[TURTLESHELL_CHANGELING])
        .counters(P0, &TURTLESHELL_CHANGELING, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let t = bf(&s, P0, &TURTLESHELL_CHANGELING);
    let i = ability_index(&s, t, "Switch this creature");
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, t), (Some(6), Some(3)), "3/6 switched");
}

/// Wings of Velis Vel: until end of turn, target creature has base power and
/// toughness 4/4, gains all creature types, and gains flying.
#[test]
fn wings_of_velis_vel_makes_a_four_four_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[WINGS_OF_VELIS_VEL])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &WINGS_OF_VELIS_VEL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bear), (Some(5), Some(5)), "counters still apply");
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.characteristics(bear).unwrap().has_subtype("Merfolk"));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert_eq!(stats(&s, bear), (Some(3), Some(3)));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// Zephyr Net: enchanted creature has defender and flying.
#[test]
fn zephyr_net_gives_defender_and_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ZEPHYR_NET, P0, &GRIZZLY_BEARS)
        .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::Defender));
    assert!(try_declare_attack(&s, P0, &[bear], P1).is_err());
}

/// Mistbind Clique: "Champion a Faerie ... When a Faerie is championed
/// with this creature, tap all lands target player controls." A changeling
/// is a Faerie (rule 702.73a).
#[test]
fn mistbind_clique_champions_a_faerie_and_taps_lands() {
    let s = Scenario::new()
        .hand(P0, &[MISTBIND_CLIQUE])
        .battlefield(P0, &[CHANGELING_WAYFINDER, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let wayfinder = s.find_on_battlefield(P0, &CHANGELING_WAYFINDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MISTBIND_CLIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Only another Faerie may be championed.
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
    let s = choose(&s, P0, vec![wayfinder]);
    assert!(s.find_on_battlefield(P0, &CHANGELING_WAYFINDER).is_none());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(
        s.battlefield
            .iter()
            .filter(|id| s.object(**id).unwrap().controller == P1)
            .all(|id| s.object(*id).unwrap().tapped)
    );
}

/// Mistbind Clique: with no other Faerie, it is sacrificed and nothing is
/// championed.
#[test]
fn mistbind_clique_without_a_faerie_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[MISTBIND_CLIQUE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MISTBIND_CLIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &MISTBIND_CLIQUE).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Its leaves trigger returns nothing.
    let s = resolve_stack(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// P0 casts Grizzly Bears; P1, with Guile, counters it with Counterspell.
fn guile_counterspells_bears() -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GUILE])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = s.stack[0].source_object();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

/// Guile: "If a spell or ability you control would counter a spell,
/// instead exile that spell and you may play that card without paying its
/// mana cost." Ruling: the spell is exiled, never countered; casting it is
/// optional.
#[test]
fn guile_exiles_the_spell_and_lets_you_cast_it() {
    let s = guile_counterspells_bears();
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let card = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
        .expect("exiled");
    let s = cast_from(
        &s,
        P1,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Guile ruling: "Exiling the spell is mandatory. Casting it is not."
#[test]
fn guile_the_exiled_card_may_stay_in_exile() {
    let s = guile_counterspells_bears();
    let s = option(&s, P1, 0);
    let s = resolve_stack(&s);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Guile: "can't be blocked except by three or more creatures".
#[test]
fn guile_needs_three_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GUILE])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let guile = s.find_on_battlefield(P0, &GUILE).unwrap();
    let s = resolve_top(&attack(&s, P0, &[guile], P1));
    let blockers = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let pairs: Vec<_> = blockers.iter().map(|b| (*b, guile)).collect();
    assert!(
        try_declare_blocks(&s, P1, &pairs).is_err(),
        "two blockers aren't enough"
    );
}

/// Answers a clash: both players keep their revealed card on top (APNAP).
fn keep_tops(s: &GameState) -> GameState {
    option(&option(s, P0, 0), P1, 0)
}

/// Broken Ambitions: the spell is countered unless its controller pays X;
/// the clash happens either way, and a won clash mills that spell's
/// controller four cards (as the countered spell last existed).
#[test]
fn broken_ambitions_counters_and_mills_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, BROKEN_AMBITIONS])
        .library(P0, &[SERRA_ANGEL, FOREST, FOREST, FOREST, FOREST, FOREST])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = cast_x(
        &s,
        P0,
        &BROKEN_AMBITIONS,
        vec![Target::Object(shock)],
        2,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The Shock's controller declines to pay {2}.
    let s = pay(&s, P0, None);
    let s = keep_tops(&s);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some(), "countered");
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).library.len(), 2, "milled four");
}

/// Captivating Glance: at your end step, a won clash gains you control of
/// the enchanted creature; otherwise the opponent gains control of it.
#[test]
fn captivating_glance_steals_on_a_won_clash() {
    for (mine, theirs, new_controller) in [(SERRA_ANGEL, FOREST, P0), (FOREST, SERRA_ANGEL, P1)] {
        let s = Scenario::new()
            .hand(P0, &[CAPTIVATING_GLANCE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[mine])
            .library(P1, &[theirs])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &CAPTIVATING_GLANCE,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |s| !s.stack.is_empty());
        let s = keep_tops(&resolve_top(&s));
        assert_eq!(s.object(bears).unwrap().controller, new_controller);
    }
}

/// Paperfin Rascal: a won clash puts a +1/+1 counter on it.
#[test]
fn paperfin_rascal_grows_on_a_won_clash() {
    let s = Scenario::new()
        .hand(P0, &[PAPERFIN_RASCAL])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PAPERFIN_RASCAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_tops(&resolve_top(&s));
    assert_eq!(s.power(bf(&s, P0, &PAPERFIN_RASCAL)), Some(3));
}

/// Ringskipper: when it dies, a won clash returns it to its owner's hand.
#[test]
fn ringskipper_returns_to_hand_on_a_won_clash() {
    let s = Scenario::new()
        .battlefield(P0, &[RINGSKIPPER])
        .hand(P0, &[SHOCK])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let skipper = bf(&s, P0, &RINGSKIPPER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(skipper)],
        Payment::from_pool(),
    ));
    let s = keep_tops(&resolve_top(&s));
    assert!(s.find_in_hand(P0, &RINGSKIPPER).is_some());
}

/// Scattering Stroke: a won clash lets you add {C} equal to the countered
/// spell's mana value at the beginning of your next main phase, if you
/// choose then.
#[test]
fn scattering_stroke_counters_and_adds_mana_next_main_phase() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, SCATTERING_STROKE])
        .library(P0, &[SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &SCATTERING_STROKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = keep_tops(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // The postcombat main phase: the delayed trigger, then yes.
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PostcombatMain);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Wanderwine Prophets: dealing combat damage to a player, you may
/// sacrifice a Merfolk to take an extra turn.
#[test]
fn wanderwine_prophets_sacrifices_a_merfolk_for_an_extra_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERWINE_PROPHETS, MERROW_REEJEREY])
        .build();
    let prophets = bf(&s, P0, &WANDERWINE_PROPHETS);
    let reejerey = bf(&s, P0, &MERROW_REEJEREY);
    let s = hit_unblocked(&s, prophets);
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    let s = resolve_top(&s);
    // It may sacrifice itself too: it chooses the Reejerey.
    let s = choose(&s, P0, vec![reejerey]);
    assert!(s.find_on_battlefield(P0, &MERROW_REEJEREY).is_none());
    assert_eq!(s.turn.extra_turns.len(), 1);
}

/// Whirlpool Whelm: a lost clash returns the creature to its owner's hand;
/// a won one lets you put it on top of its owner's library instead.
#[test]
fn whirlpool_whelm_bounces_or_tucks_on_a_won_clash() {
    let setup = |mine| {
        Scenario::new()
            .hand(P0, &[WHIRLPOOL_WHELM])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[mine])
            .library(P1, &[ISLAND])
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let s = setup(FOREST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lost = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &WHIRLPOOL_WHELM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(lost.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let s = setup(SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let won = keep_tops(&resolve_top(&cast(
        &s,
        P0,
        &WHIRLPOOL_WHELM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    let won = option(&won, P0, 1);
    let top = won.player(P1).library[0];
    assert_eq!(won.object(top).unwrap().card.oracle_id, Some(GRIZZLY_BEARS));
}
