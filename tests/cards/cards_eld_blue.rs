//! Behaviour tests for the blue Throne of Eldraine (ELD) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn hour() -> CounterKind {
    CounterKind::Named("hour".into())
}

fn knowledge() -> CounterKind {
    CounterKind::Named("knowledge".into())
}

/// Animating Faerie: "Flying".
/// Bring to Life: "Target noncreature artifact you control becomes a 0/0
/// artifact creature. Put four +1/+1 counters on it."
#[test]
fn animating_faerie_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[ANIMATING_FAERIE_BRING_TO_LIFE])
        .build();
    let faerie = s
        .find_on_battlefield(P0, &ANIMATING_FAERIE_BRING_TO_LIFE)
        .unwrap();
    assert!(s.has_keyword(faerie, Keyword::Flying));
}

#[test]
fn bring_to_life_makes_a_noncreature_artifact_a_four_four() {
    let s = Scenario::new()
        .hand(P0, &[ANIMATING_FAERIE_BRING_TO_LIFE])
        .battlefield(P0, &[SOL_RING, BEAR_CUB])
        .battlefield(P1, &[MIND_STONE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &ANIMATING_FAERIE_BRING_TO_LIFE).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    for bad in [cub, stone] {
        assert!(
            cast_adventure(
                &s,
                P0,
                card,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "a creature or an opponent's artifact is no target"
        );
    }
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.characteristics(ring).unwrap().is_creature());
    assert!(
        s.characteristics(ring)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert_eq!(s.power(ring), Some(4));
    assert_eq!(s.toughness(ring), Some(4));
    let faerie = exiled(&s, &ANIMATING_FAERIE_BRING_TO_LIFE);
    assert_eq!(s.object(faerie).unwrap().on_adventure, Some(P0));
}

/// Brazen Borrower: "Flash. Flying. This creature can block only creatures
/// with flying."
#[test]
fn brazen_borrower_has_flash_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAZEN_BORROWER_PETTY_THEFT])
        .build();
    let borrower = s
        .find_on_battlefield(P0, &BRAZEN_BORROWER_PETTY_THEFT)
        .unwrap();
    assert!(s.has_keyword(borrower, Keyword::Flash));
    assert!(s.has_keyword(borrower, Keyword::Flying));
}

#[test]
fn brazen_borrower_blocks_only_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BRAZEN_BORROWER_PETTY_THEFT])
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let borrower = s
        .find_on_battlefield(P1, &BRAZEN_BORROWER_PETTY_THEFT)
        .unwrap();
    let s = attack(&s, P0, &[cub, angel], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: borrower,
                    attacker: cub
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't block a creature without flying"
    );
    let s = block(&s, P1, borrower, angel);
    assert!(s.object(borrower).is_some());
}

/// Petty Theft: "Return target nonland permanent an opponent controls to its
/// owner's hand."
#[test]
fn petty_theft_bounces_an_opposing_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[BRAZEN_BORROWER_PETTY_THEFT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &BRAZEN_BORROWER_PETTY_THEFT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    for bad in [cub, island] {
        assert!(
            cast_adventure(
                &s,
                P0,
                card,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "your own permanent or a land is no target"
        );
    }
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let borrower = exiled(&s, &BRAZEN_BORROWER_PETTY_THEFT);
    assert_eq!(s.object(borrower).unwrap().on_adventure, Some(P0));
}

/// Corridor Monitor: "When this creature enters, untap target artifact or
/// creature you control."
#[test]
fn corridor_monitor_untaps_an_artifact_or_creature_you_control() {
    for (tapped, pick_artifact) in [(BEAR_CUB, false), (SOL_RING, true)] {
        let tapped = &tapped;
        let s = Scenario::new()
            .hand(P0, &[CORRIDOR_MONITOR])
            .battlefield_tapped(P0, std::slice::from_ref(tapped))
            .battlefield_tapped(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let target = s.find_on_battlefield(P0, tapped).unwrap();
        let foe = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CORRIDOR_MONITOR,
            vec![],
            Payment::from_pool(),
        ));
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(foe)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "an opponent's creature is no target"
        );
        let s = choose_targets(&s, P0, vec![Target::Object(target)]);
        let s = resolve_top(&s);
        assert!(!s.object(target).unwrap().tapped, "{pick_artifact}");
        assert!(s.object(foe).unwrap().tapped);
    }
}

/// Didn't Say Please: "Counter target spell. Its controller mills three
/// cards."
#[test]
fn didnt_say_please_counters_and_mills_its_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SERRA_ANGEL])
        .hand(P0, &[DIDNT_SAY_PLEASE])
        .mana(P1, ManaType::White, 5)
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .library(P1, &[ISLAND; 5])
        .build();
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIDNT_SAY_PLEASE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P1).library.len(), 2, "its controller mills three");
    assert_eq!(s.player(P0).library.len(), 5);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Emry, Lurker of the Loch: "Affinity for artifacts. When Emry enters, mill
/// four cards. {T}: Choose target artifact card in your graveyard. You may
/// cast that card this turn."
#[test]
fn emry_costs_less_per_artifact_and_mills_four() {
    let s = Scenario::new()
        .hand(P0, &[EMRY_LURKER_OF_THE_LOCH])
        .battlefield(P0, &[SOL_RING, MIND_STONE])
        .library(P0, &[ISLAND; 6])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMRY_LURKER_OF_THE_LOCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &EMRY_LURKER_OF_THE_LOCH)
            .is_some()
    );
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

#[test]
fn emry_without_artifacts_costs_full_price() {
    let s = Scenario::new()
        .hand(P0, &[EMRY_LURKER_OF_THE_LOCH])
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &EMRY_LURKER_OF_THE_LOCH,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn emry_lets_you_cast_an_artifact_card_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[EMRY_LURKER_OF_THE_LOCH])
        .graveyard(P0, &[SOL_RING, BEAR_CUB])
        .graveyard(P1, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let emry = s.find_on_battlefield(P0, &EMRY_LURKER_OF_THE_LOCH).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let stone = s.find_in_graveyard(P1, &MIND_STONE).unwrap();
    let index = ability_index(&s, emry, "You may cast that card");
    for bad in [cub, stone] {
        assert!(
            activate(
                &s,
                P0,
                emry,
                index,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "only an artifact card in your graveyard"
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            emry,
            index,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast_from(&s, P0, ring, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Fae of Wishes: "Flying. {1}{U}, Discard two cards: Return this creature
/// to its owner's hand."
#[test]
fn fae_of_wishes_returns_to_hand_for_two_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[FAE_OF_WISHES_GRANTED])
        .hand(P0, &[ISLAND, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let fae = s.find_on_battlefield(P0, &FAE_OF_WISHES_GRANTED).unwrap();
    assert!(s.has_keyword(fae, Keyword::Flying));
    let index = ability_index(&s, fae, "Return this creature");
    let cards = s.player(P0).hand.clone();
    let mut payment = Payment::from_pool();
    payment.additional = cards.iter().map(|c| AdditionalCost::Discard(*c)).collect();
    let s = activate(&s, P0, fae, index, vec![], payment).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &FAE_OF_WISHES_GRANTED).is_none());
    assert!(s.find_in_hand(P0, &FAE_OF_WISHES_GRANTED).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn fae_of_wishes_needs_two_cards_to_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[FAE_OF_WISHES_GRANTED])
        .hand(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let fae = s.find_on_battlefield(P0, &FAE_OF_WISHES_GRANTED).unwrap();
    let index = ability_index(&s, fae, "Return this creature");
    assert!(activate(&s, P0, fae, index, vec![], Payment::from_pool()).is_err());
}

/// Granted: "You may reveal a noncreature card you own from outside the game
/// and put it into your hand."
#[test]
fn granted_fetches_a_noncreature_card_from_outside_the_game() {
    let s = Scenario::new()
        .hand(P0, &[FAE_OF_WISHES_GRANTED])
        .sideboard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand(P0, &FAE_OF_WISHES_GRANTED).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::FromOutsideGame { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![1], "only the noncreature card"),
        other => panic!("expected a wish, got {other:?}"),
    }
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).sideboard.len(), 1);
    let fae = exiled(&s, &FAE_OF_WISHES_GRANTED);
    assert_eq!(s.object(fae).unwrap().on_adventure, Some(P0));
}

/// Folio of Fancies: "Players have no maximum hand size. {X}{X}, {T}: Each
/// player draws X cards. {2}{U}, {T}: Each opponent mills cards equal to the
/// number of cards in their hand."
#[test]
fn folio_of_fancies_has_no_maximum_hand_size_for_either_player() {
    let s = Scenario::new()
        .battlefield(P0, &[FOLIO_OF_FANCIES])
        .unknown_hand(P0, 9)
        .unknown_hand(P1, 9)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(s.player(P0).hand.len(), 9, "P0 keeps all of them");
    assert_eq!(s.player(P1).hand.len(), 10, "P1 keeps all of them");
}

#[test]
fn folio_of_fancies_draws_x_for_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[FOLIO_OF_FANCIES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let folio = s.find_on_battlefield(P0, &FOLIO_OF_FANCIES).unwrap();
    let index = ability_index(&s, folio, "Each player draws X cards");
    let s =
        resolve_top(&activate_x(&s, P0, folio, index, vec![], Payment::from_pool(), 2).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);
}

#[test]
fn folio_of_fancies_mills_an_opponent_for_their_hand_size() {
    let s = Scenario::new()
        .battlefield(P0, &[FOLIO_OF_FANCIES])
        .unknown_hand(P0, 4)
        .unknown_hand(P1, 3)
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let folio = s.find_on_battlefield(P0, &FOLIO_OF_FANCIES).unwrap();
    let index = ability_index(&s, folio, "Each opponent mills");
    let s = resolve_top(&activate(&s, P0, folio, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P0).library.len(), 6, "only opponents mill");
}

/// Frogify: "Enchanted creature loses all abilities and is a blue Frog
/// creature with base power and toughness 1/1."
#[test]
fn frogify_makes_a_creature_a_vanilla_blue_one_one_frog() {
    let s = Scenario::new()
        .hand(P0, &[FROGIFY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROGIFY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(1));
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_subtype("Frog"));
    assert!(!c.has_subtype("Angel"));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

#[test]
fn frogify_enchants_only_creatures() {
    let s = Scenario::new()
        .hand(P0, &[FROGIFY])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FROGIFY,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Gadwick, the Wizened: "When Gadwick enters, draw X cards. Whenever you
/// cast a blue spell, tap target nonland permanent an opponent controls."
#[test]
fn gadwick_draws_x_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[GADWICK_THE_WIZENED])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.find_in_hand(P0, &GADWICK_THE_WIZENED).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GADWICK_THE_WIZENED).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn gadwick_taps_an_opposing_nonland_permanent_when_you_cast_a_blue_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GADWICK_THE_WIZENED])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .hand(P0, &[OPT, BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    // A nonblue spell doesn't trigger it.
    let s_cub = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s_cub.stack.len(), 1);
    assert!(s_cub.pending.is_none(), "a green spell doesn't trigger it");
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(island)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land is no target"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.object(island).unwrap().tapped);
}

/// Hypnotic Sprite: "Flying". Mesmeric Glare: "Counter target spell with
/// mana value 3 or less."
#[test]
fn hypnotic_sprite_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[HYPNOTIC_SPRITE_MESMERIC_GLARE])
        .build();
    let sprite = s
        .find_on_battlefield(P0, &HYPNOTIC_SPRITE_MESMERIC_GLARE)
        .unwrap();
    assert!(s.has_keyword(sprite, Keyword::Flying));
}

#[test]
fn mesmeric_glare_counters_only_a_spell_with_mana_value_three_or_less() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[OPT, SERRA_ANGEL])
        .hand(P0, &[HYPNOTIC_SPRITE_MESMERIC_GLARE])
        .mana(P1, ManaType::White, 5)
        .mana(P1, ManaType::Blue, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let glare = s.find_in_hand(P0, &HYPNOTIC_SPRITE_MESMERIC_GLARE).unwrap();
    // A mana value 5 spell is no target.
    let big = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel = big.stack[0].source_object();
    let big = act(&big, GameAction::pass(P1));
    assert!(
        cast_adventure(
            &big,
            P0,
            glare,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A mana value 1 spell is.
    let small = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let opt = small.stack[0].source_object();
    let small = act(&small, GameAction::pass(P1));
    let small = resolve_top(
        &cast_adventure(
            &small,
            P0,
            glare,
            vec![Target::Object(opt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(small.stack.is_empty());
    assert!(small.find_in_graveyard(P1, &OPT).is_some());
    let sprite = exiled(&small, &HYPNOTIC_SPRITE_MESMERIC_GLARE);
    assert_eq!(small.object(sprite).unwrap().on_adventure, Some(P0));
}

/// Into the Story: "This spell costs {3} less to cast if an opponent has
/// seven or more cards in their graveyard. Draw four cards."
#[test]
fn into_the_story_costs_three_less_with_seven_cards_in_an_opponents_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[INTO_THE_STORY])
        .graveyard(P1, &[ISLAND; 7])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &INTO_THE_STORY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 4);
}

#[test]
fn into_the_story_costs_full_price_with_six_or_only_your_own_graveyard() {
    for (mine, theirs) in [(0, 6), (7, 0)] {
        let s = Scenario::new()
            .hand(P0, &[INTO_THE_STORY])
            .graveyard(P0, &vec![ISLAND; mine])
            .graveyard(P1, &vec![ISLAND; theirs])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        assert!(try_cast(&s, P0, &INTO_THE_STORY, vec![], Payment::from_pool()).is_err());
    }
    let s = Scenario::new()
        .hand(P0, &[INTO_THE_STORY])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &INTO_THE_STORY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// The Magic Mirror: "This spell costs {1} less to cast for each instant and
/// sorcery card in your graveyard. You have no maximum hand size. At the
/// beginning of your upkeep, put a knowledge counter on The Magic Mirror,
/// then draw a card for each knowledge counter on The Magic Mirror."
#[test]
fn the_magic_mirror_costs_less_per_instant_and_sorcery_in_your_graveyard() {
    let build = |graveyard: &[OracleId], colorless: u32| {
        Scenario::new()
            .hand(P0, &[THE_MAGIC_MIRROR])
            .graveyard(P0, graveyard)
            .graveyard(P1, &[OPT])
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Colorless, colorless)
            .build()
    };
    let s = build(&[OPT, LIGHTNING_BOLT, BEAR_CUB], 4);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_MAGIC_MIRROR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THE_MAGIC_MIRROR).is_some());
    let s = build(&[OPT, LIGHTNING_BOLT, BEAR_CUB], 3);
    assert!(
        try_cast(&s, P0, &THE_MAGIC_MIRROR, vec![], Payment::from_pool()).is_err(),
        "creature cards and the opponent's graveyard don't count"
    );
}

#[test]
fn the_magic_mirror_grows_its_draws_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MAGIC_MIRROR])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .step(Step::End)
        .build();
    let mirror = s.find_on_battlefield(P0, &THE_MAGIC_MIRROR).unwrap();
    let at_upkeep = |turn: u32| {
        move |s: &GameState| {
            s.turn.number == turn && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        }
    };
    // P1's upkeep: it isn't P0's.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, at_upkeep(3));
    let s = resolve_top(&s);
    assert_eq!(s.object(mirror).unwrap().counter(&knowledge()), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Put a second counter on it by hand: the next upkeep draws two.
    let s = advance_until(&s, at_upkeep(5));
    let s = resolve_top(&s);
    assert_eq!(s.object(mirror).unwrap().counter(&knowledge()), 2);
    assert_eq!(s.player(P0).hand.len(), 1 + 1 + 2 + 1 - 1);
}

#[test]
fn the_magic_mirror_leaves_no_maximum_hand_size() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MAGIC_MIRROR])
        .unknown_hand(P0, 9)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(s.player(P0).hand.len(), 9);
}

/// Mantle of Tides: "Equipped creature gets +1/+2. Whenever you draw your
/// second card each turn, attach this Equipment to target creature you
/// control. Equip {3}"
#[test]
fn mantle_of_tides_gives_plus_one_plus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MANTLE_OF_TIDES, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.toughness(cub), Some(4));
}

#[test]
fn mantle_of_tides_attaches_on_the_second_draw_of_a_turn() {
    let s = Scenario::new()
        .hand(P0, &[DIVINATION, DIVINATION])
        .battlefield(P0, &[MANTLE_OF_TIDES, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mantle = s.find_on_battlefield(P0, &MANTLE_OF_TIDES).unwrap();
    // Divination draws two: the second draw triggers it.
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature you control"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(mantle).unwrap().attached_to, Some(cub));
    // The next draw this turn is the fourth, not the second: no trigger.
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Merfolk Secretkeeper: vanilla 0/4. Venture Deeper: "Target player mills
/// four cards."
#[test]
fn venture_deeper_mills_a_target_player_four() {
    for (target, library) in [(P1, P1), (P0, P0)] {
        let s = Scenario::new()
            .hand(P0, &[MERFOLK_SECRETKEEPER_VENTURE_DEEPER])
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let card = s
            .find_in_hand(P0, &MERFOLK_SECRETKEEPER_VENTURE_DEEPER)
            .unwrap();
        let s = resolve_top(
            &cast_adventure(
                &s,
                P0,
                card,
                vec![Target::Player(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(s.player(library).library.len(), 2);
        assert_eq!(s.player(library).graveyard.len(), 4);
        let keeper = exiled(&s, &MERFOLK_SECRETKEEPER_VENTURE_DEEPER);
        assert_eq!(s.object(keeper).unwrap().on_adventure, Some(P0));
    }
}

#[test]
fn merfolk_secretkeeper_is_a_zero_four() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_SECRETKEEPER_VENTURE_DEEPER])
        .build();
    let keeper = s
        .find_on_battlefield(P0, &MERFOLK_SECRETKEEPER_VENTURE_DEEPER)
        .unwrap();
    assert_eq!(s.power(keeper), Some(0));
    assert_eq!(s.toughness(keeper), Some(4));
}

/// Midnight Clock: "{T}: Add {U}. {2}{U}: Put an hour counter on this
/// artifact. At the beginning of each upkeep, put an hour counter on this
/// artifact. When the twelfth hour counter is put on this artifact, shuffle
/// your hand and graveyard into your library, then draw seven cards. Exile
/// this artifact."
#[test]
fn midnight_clock_taps_for_blue_and_takes_counters_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MIDNIGHT_CLOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let clock = s.find_on_battlefield(P0, &MIDNIGHT_CLOCK).unwrap();
    let index = ability_index(&s, clock, "Put an hour counter");
    let s = resolve_top(&activate(&s, P0, clock, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(clock).unwrap().counter(&hour()), 1);
    let s = activate(&s, P0, clock, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn midnight_clock_gets_a_counter_at_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[MIDNIGHT_CLOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .build();
    let clock = s.find_on_battlefield(P0, &MIDNIGHT_CLOCK).unwrap();
    for turn in [2, 3] {
        let s2 = advance_until(&s, |s| {
            s.turn.number == turn && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s2 = resolve_top(&s2);
        assert_eq!(
            s2.object(clock).unwrap().counter(&hour()),
            turn - 1,
            "turn {turn}: either player's upkeep"
        );
    }
}

#[test]
fn midnight_clock_twelfth_counter_resets_your_hand_and_exiles_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MIDNIGHT_CLOCK])
        .counters(P0, &MIDNIGHT_CLOCK, hour(), 11)
        .hand(P0, &[BEAR_CUB, ISLAND])
        .graveyard(P0, &[OPT, LIGHTNING_BOLT, ISLAND])
        .graveyard(P1, &[OPT])
        .hand(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let clock = s.find_on_battlefield(P0, &MIDNIGHT_CLOCK).unwrap();
    let index = ability_index(&s, clock, "Put an hour counter");
    let s = activate(&s, P0, clock, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    // The counter trigger is on the stack above nothing else.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 10 + 5 - 7);
    assert!(s.find_on_battlefield(P0, &MIDNIGHT_CLOCK).is_none());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some(), "only yours");
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Mirrormade: "You may have this enchantment enter as a copy of any artifact
/// or enchantment on the battlefield."
#[test]
fn mirrormade_copies_an_artifact_or_an_enchantment_or_stays_itself() {
    let s = Scenario::new()
        .hand(P0, &[MIRRORMADE])
        .battlefield(P1, &[SOL_RING, PROPAGANDA, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let propaganda = s.find_on_battlefield(P1, &PROPAGANDA).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &MIRRORMADE, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![cub]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature isn't an artifact or enchantment"
    );
    let copy_ring = choose(&s, P0, vec![ring]);
    assert!(copy_ring.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(copy_ring.find_on_battlefield(P0, &MIRRORMADE).is_none());
    let copy_propaganda = choose(&s, P0, vec![propaganda]);
    assert!(
        copy_propaganda
            .find_on_battlefield(P0, &PROPAGANDA)
            .is_some()
    );
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &MIRRORMADE).is_some());
}

/// Mistford River Turtle: "Whenever this creature attacks, another target
/// attacking non-Human creature can't be blocked this turn."
#[test]
fn mistford_river_turtle_makes_another_attacking_non_human_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTFORD_RIVER_TURTLE, BEAR_CUB, CHARMING_PRINCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let turtle = s.find_on_battlefield(P0, &MISTFORD_RIVER_TURTLE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let prince = s.find_on_battlefield(P0, &CHARMING_PRINCE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[turtle, cub, prince], P1);
    for bad in [turtle, prince] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "not itself, not a Human"
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: cub,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "can't be blocked");
    let s = block(&s, P1, angel, turtle);
    assert!(s.object(angel).is_some());
}

/// Moonlit Scavengers: "When this creature enters, if you control an artifact
/// or enchantment, return target creature an opponent controls to its
/// owner's hand."
#[test]
fn moonlit_scavengers_bounces_a_creature_if_you_control_an_artifact_or_enchantment() {
    for helper in [SOL_RING, PROPAGANDA] {
        let s = Scenario::new()
            .hand(P0, &[MOONLIT_SCAVENGERS])
            .battlefield(P0, &[helper, BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 6)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MOONLIT_SCAVENGERS,
            vec![],
            Payment::from_pool(),
        ));
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(cub)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only a creature an opponent controls"
        );
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
        assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    }
}

#[test]
fn moonlit_scavengers_does_nothing_without_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[MOONLIT_SCAVENGERS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOONLIT_SCAVENGERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no trigger: only your artifacts count");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Mystical Dispute: "This spell costs {2} less to cast if it targets a blue
/// spell. Counter target spell unless its controller pays {3}."
#[test]
fn mystical_dispute_costs_two_less_against_a_blue_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[OPT, LIGHTNING_BOLT])
        .hand(P0, &[MYSTICAL_DISPUTE])
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bolt = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = act(&bolt, GameAction::pass(P1));
    let bolt_id = bolt.stack[0].source_object();
    assert!(
        try_cast(
            &bolt,
            P0,
            &MYSTICAL_DISPUTE,
            vec![Target::Object(bolt_id)],
            Payment::from_pool()
        )
        .is_err(),
        "a red spell: full price"
    );
    let opt = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let opt_id = opt.stack[0].source_object();
    let opt = act(&opt, GameAction::pass(P1));
    let opt = cast(
        &opt,
        P0,
        &MYSTICAL_DISPUTE,
        vec![Target::Object(opt_id)],
        Payment::from_pool(),
    );
    assert_eq!(opt.stack.len(), 2, "cast for {{U}}");
}

#[test]
fn mystical_dispute_counters_unless_its_controller_pays_three() {
    for pays in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[OPT])
            .hand(P0, &[MYSTICAL_DISPUTE])
            .mana(P1, ManaType::Blue, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Colorless, 3)
            .unknown_library(P1, 3)
            .build();
        let opt = cast(&s, P1, &OPT, vec![], Payment::from_pool());
        let opt_id = opt.stack[0].source_object();
        let s = act(&opt, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &MYSTICAL_DISPUTE,
            vec![Target::Object(opt_id)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P1,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        assert_eq!(
            s.find_in_graveyard(P1, &OPT).is_some(),
            !pays,
            "countered unless it paid"
        );
        assert_eq!(s.stack.len(), usize::from(pays));
    }
}

/// Overwhelmed Apprentice: "When this creature enters, each opponent mills
/// two cards. Then you scry 2."
#[test]
fn overwhelmed_apprentice_mills_each_opponent_two_then_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[OVERWHELMED_APPRENTICE])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL])
        .library(P1, &[ISLAND; 4])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERWHELMED_APPRENTICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3, "you don't mill");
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

/// Queen of Ice: "Whenever this creature deals combat damage to a creature,
/// tap that creature. It doesn't untap during its controller's next untap
/// step."
#[test]
fn queen_of_ice_freezes_a_creature_it_damages_in_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_OF_ICE_RAGE_OF_WINTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::DeclareAttackers)
        .build();
    let queen = s
        .find_on_battlefield(P0, &QUEEN_OF_ICE_RAGE_OF_WINTER)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[queen], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, queen);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    // Its controller's next untap step (turn 2) leaves it tapped; the one
    // after (turn 4) untaps it.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(angel).unwrap().tapped, "stays tapped");
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(!s.object(angel).unwrap().tapped, "untaps a turn later");
}

#[test]
fn queen_of_ice_unblocked_damage_to_a_player_does_not_freeze_anything() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_OF_ICE_RAGE_OF_WINTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let queen = s
        .find_on_battlefield(P0, &QUEEN_OF_ICE_RAGE_OF_WINTER)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[queen], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    assert!(s.stack.is_empty());
    assert!(!s.object(angel).unwrap().tapped);
}

/// Rage of Winter: "Tap target creature. It doesn't untap during its
/// controller's next untap step."
#[test]
fn rage_of_winter_taps_and_freezes_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[QUEEN_OF_ICE_RAGE_OF_WINTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[SOL_RING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &QUEEN_OF_ICE_RAGE_OF_WINTER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature"
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(angel).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(angel).unwrap().tapped);
}

/// Sage of the Falls: "Whenever this creature or another non-Human creature
/// you control enters, you may draw a card. If you do, discard a card."
#[test]
fn sage_of_the_falls_loots_for_non_humans_you_control() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SAGE_OF_THE_FALLS])
            .hand(P0, &[BEAR_CUB, CHARMING_PRINCE])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ));
    let s = option(&s, P0, 1);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    // A Human doesn't trigger it.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHARMING_PRINCE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() || !matches!(s.pending, Some(Decision::EffectChoice { .. })));
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn sage_of_the_falls_triggers_for_itself_even_though_it_is_not_a_human() {
    let s = Scenario::new()
        .hand(P0, &[SAGE_OF_THE_FALLS])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAGE_OF_THE_FALLS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
}

#[test]
fn sage_of_the_falls_ignores_an_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_THE_FALLS])
        .hand(P1, &[BEAR_CUB])
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

/// So Tiny: "Flash. Enchant creature. Enchanted creature gets -2/-0. It gets
/// -6/-0 instead as long as its controller has seven or more cards in their
/// graveyard."
#[test]
fn so_tiny_shrinks_by_two_or_six_by_the_enchanted_controllers_graveyard() {
    for (theirs, mine, power) in [(0, 0, 2), (6, 0, 2), (7, 0, -2), (0, 9, 2)] {
        let s = Scenario::new()
            .hand(P0, &[SO_TINY])
            .battlefield(P1, &[SERRA_ANGEL])
            .graveyard(P1, &vec![ISLAND; theirs])
            .graveyard(P0, &vec![ISLAND; mine])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SO_TINY,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(angel), Some(power), "{theirs}/{mine}");
        assert_eq!(s.toughness(angel), Some(4));
    }
}

#[test]
fn so_tiny_has_flash() {
    let s = Scenario::new().hand(P0, &[SO_TINY]).build();
    let card = s.find_in_hand(P0, &SO_TINY).unwrap();
    assert!(s.has_keyword(card, Keyword::Flash));
}

/// Steelgaze Griffin: "Flying. Whenever you draw your second card each turn,
/// this creature gets +2/+0 until end of turn."
#[test]
fn steelgaze_griffin_gets_plus_two_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[STEELGAZE_GRIFFIN])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let griffin = s.find_on_battlefield(P0, &STEELGAZE_GRIFFIN).unwrap();
    assert!(s.has_keyword(griffin, Keyword::Flying));
    assert_eq!(s.power(griffin), Some(2));
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(griffin), Some(4));
    assert_eq!(s.toughness(griffin), Some(4));
}

#[test]
fn steelgaze_griffin_ignores_a_single_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[STEELGAZE_GRIFFIN, FOLIO_OF_FANCIES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let griffin = s.find_on_battlefield(P0, &STEELGAZE_GRIFFIN).unwrap();
    let folio = s.find_on_battlefield(P0, &FOLIO_OF_FANCIES).unwrap();
    let index = ability_index(&s, folio, "Each player draws X cards");
    let s =
        resolve_top(&activate_x(&s, P0, folio, index, vec![], Payment::from_pool(), 1).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(griffin), Some(2));
}

/// Stolen by the Fae: "Return target creature with mana value X to its
/// owner's hand. You create X 1/1 blue Faerie creature tokens with flying."
#[test]
fn stolen_by_the_fae_bounces_a_creature_with_mana_value_x_and_makes_x_faeries() {
    let s = Scenario::new()
        .hand(P0, &[STOLEN_BY_THE_FAE])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand(P0, &STOLEN_BY_THE_FAE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let x_cast = |target: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(x_cast(angel).is_err(), "mana value 5, not 2");
    let s = resolve_top(&x_cast(cub).unwrap());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    let faeries: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Faerie Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(faeries.len(), 2, "X = 2");
    assert!(faeries.iter().all(|f| s.has_keyword(*f, Keyword::Flying)));
}

/// Syr Elenora, the Discerning: "power is equal to the number of cards in
/// your hand. When Syr Elenora enters, draw a card. Spells your opponents
/// cast that target Syr Elenora cost {2} more to cast."
#[test]
fn syr_elenora_has_power_equal_to_your_hand_and_draws_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[SYR_ELENORA_THE_DISCERNING, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYR_ELENORA_THE_DISCERNING,
        vec![],
        Payment::from_pool(),
    ));
    let elenora = s
        .find_on_battlefield(P0, &SYR_ELENORA_THE_DISCERNING)
        .unwrap();
    assert_eq!(s.power(elenora), Some(2), "two cards in hand");
    let s = resolve_top(&s);
    assert_eq!(s.power(elenora), Some(3), "after the draw");
    assert_eq!(s.toughness(elenora), Some(4));
}

#[test]
fn syr_elenora_taxes_opposing_spells_that_target_her() {
    let build = |red: u32| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SYR_ELENORA_THE_DISCERNING, BEAR_CUB])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, red)
            .build()
    };
    let s = build(1);
    let elenora = s
        .find_on_battlefield(P0, &SYR_ELENORA_THE_DISCERNING)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(elenora)],
            Payment::from_pool()
        )
        .is_err(),
        "{{R}} isn't enough"
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_ok(),
        "other targets cost the usual"
    );
    let s = build(3);
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(elenora)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Tome Raider: "Flying. When this creature enters, draw a card."
#[test]
fn tome_raider_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[TOME_RAIDER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TOME_RAIDER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let raider = s.find_on_battlefield(P0, &TOME_RAIDER).unwrap();
    assert!(s.has_keyword(raider, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Turn into a Pumpkin: "Return target nonland permanent to its owner's
/// hand. Draw a card. Adamant: if three blue mana was spent, create a Food."
#[test]
fn turn_into_a_pumpkin_bounces_and_draws_with_a_food_only_with_adamant() {
    for (blue, other, food) in [(3, 1, true), (1, 3, false)] {
        let s = Scenario::new()
            .hand(P0, &[TURN_INTO_A_PUMPKIN])
            .battlefield(P1, &[SERRA_ANGEL, ISLAND])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, blue)
            .mana(P0, ManaType::Red, other)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
        if food {
            assert!(
                try_cast(
                    &s,
                    P0,
                    &TURN_INTO_A_PUMPKIN,
                    vec![Target::Object(island)],
                    Payment::from_pool()
                )
                .is_err(),
                "a land is no target"
            );
        }
        let s = resolve_top(&cast(
            &s,
            P0,
            &TURN_INTO_A_PUMPKIN,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(
            s.find_on_battlefield_named(P0, "Food Token").is_some(),
            food,
            "{blue} blue"
        );
    }
}

/// Unexplained Vision: "Draw three cards. Adamant: if three blue mana was
/// spent, scry 3."
#[test]
fn unexplained_vision_scries_only_with_adamant() {
    for (blue, other, scry) in [(3, 2, true), (2, 3, false)] {
        let s = Scenario::new()
            .hand(P0, &[UNEXPLAINED_VISION])
            .unknown_library(P0, 6)
            .mana(P0, ManaType::Blue, blue)
            .mana(P0, ManaType::Red, other)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &UNEXPLAINED_VISION,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), 3);
        assert_eq!(
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Scry { .. },
                    ..
                })
            ),
            scry,
            "{blue} blue"
        );
    }
}

/// Vantress Gargoyle: "Flying. Can't attack unless defending player has seven
/// or more cards in their graveyard. Can't block unless you have four or more
/// cards in hand. {T}: Each player mills a card."
#[test]
fn vantress_gargoyle_attacks_only_against_seven_cards_in_the_graveyard() {
    for (cards, can) in [(6, false), (7, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[VANTRESS_GARGOYLE])
            .graveyard(P1, &vec![ISLAND; cards])
            .graveyard(P0, &[ISLAND; 9])
            .step(Step::DeclareAttackers)
            .build();
        let gargoyle = s.find_on_battlefield(P0, &VANTRESS_GARGOYLE).unwrap();
        let attempt = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: gargoyle,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(attempt.is_ok(), can, "{cards} cards");
    }
}

#[test]
fn vantress_gargoyle_blocks_only_with_four_cards_in_hand() {
    for (hand, can) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[VANTRESS_GARGOYLE])
            .unknown_hand(P1, hand)
            .step(Step::DeclareAttackers)
            .build();
        let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
        let gargoyle = s.find_on_battlefield(P1, &VANTRESS_GARGOYLE).unwrap();
        let s = attack(&s, P0, &[angel], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let attempt = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: gargoyle,
                    attacker: angel,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(attempt.is_ok(), can, "{hand} cards");
    }
}

#[test]
fn vantress_gargoyle_mills_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[VANTRESS_GARGOYLE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let gargoyle = s.find_on_battlefield(P0, &VANTRESS_GARGOYLE).unwrap();
    let index = ability_index(&s, gargoyle, "Each player mills");
    let s = resolve_top(&activate(&s, P0, gargoyle, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Vantress Paladin: "Flying. Adamant: enters with a +1/+1 counter if three
/// blue mana was spent."
#[test]
fn vantress_paladin_gets_a_counter_only_with_adamant() {
    for (blue, other, power) in [(3, 1, 3), (1, 3, 2)] {
        let s = Scenario::new()
            .hand(P0, &[VANTRESS_PALADIN])
            .mana(P0, ManaType::Blue, blue)
            .mana(P0, ManaType::Red, other)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &VANTRESS_PALADIN,
            vec![],
            Payment::from_pool(),
        ));
        let paladin = s.find_on_battlefield(P0, &VANTRESS_PALADIN).unwrap();
        assert_eq!(s.power(paladin), Some(power), "{blue} blue");
        assert!(s.has_keyword(paladin, Keyword::Flying));
    }
}

/// Wishful Merfolk: "Defender. {1}{U}: This creature loses defender and
/// becomes a Human until end of turn."
#[test]
fn wishful_merfolk_can_lose_defender_and_become_a_human() {
    let s = Scenario::new()
        .battlefield(P0, &[WISHFUL_MERFOLK])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let merfolk = s.find_on_battlefield(P0, &WISHFUL_MERFOLK).unwrap();
    assert!(s.has_keyword(merfolk, Keyword::Defender));
    let attack_with = |s: &GameState| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: merfolk,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let to_attackers = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    assert!(attack_with(&to_attackers(&s)).is_err(), "defender");
    let index = ability_index(&s, merfolk, "loses defender");
    let s = resolve_top(&activate(&s, P0, merfolk, index, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(merfolk, Keyword::Defender));
    let c = s.characteristics(merfolk).unwrap();
    assert!(c.has_subtype("Human"));
    assert!(!c.has_subtype("Merfolk"));
    assert!(attack_with(&to_attackers(&s)).is_ok());
}

/// Witching Well: "When this artifact enters, scry 2. {3}{U}, Sacrifice this
/// artifact: Draw two cards."
#[test]
fn witching_well_scries_two_and_sacrifices_to_draw_two() {
    let s = Scenario::new()
        .hand(P0, &[WITCHING_WELL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &WITCHING_WELL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let well = s.find_on_battlefield(P0, &WITCHING_WELL).unwrap();
    let index = ability_index(&s, well, "Draw two cards");
    let s = resolve_top(&activate(&s, P0, well, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &WITCHING_WELL).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Oko's Accomplices: a 2/3 with flying.
#[test]
fn okos_accomplices_is_a_two_three_flyer() {
    let s = Scenario::new().battlefield(P0, &[OKOS_ACCOMPLICES]).build();
    let faeries = s.find_on_battlefield(P0, &OKOS_ACCOMPLICES).unwrap();
    assert!(s.has_keyword(faeries, Keyword::Flying));
    assert_eq!((s.power(faeries), s.toughness(faeries)), (Some(2), Some(3)));
}

/// Faerie Formation: "{3}{U}: Create a 1/1 blue Faerie creature token with
/// flying. Draw a card."
#[test]
fn faerie_formation_makes_a_faerie_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[FAERIE_FORMATION])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let formation = s.find_on_battlefield(P0, &FAERIE_FORMATION).unwrap();
    assert!(s.has_keyword(formation, Keyword::Flying));
    let index = ability_index(&s, formation, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, formation, index, vec![], Payment::from_pool()).unwrap());
    let faerie = s.find_on_battlefield_named(P0, "Faerie Token").unwrap();
    assert!(s.has_keyword(faerie, Keyword::Flying));
    assert_eq!(s.power(faerie), Some(1));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Shimmer Dragon: "Flying. As long as you control four or more artifacts,
/// this creature has hexproof. Tap two untapped artifacts you control: Draw a
/// card."
#[test]
fn shimmer_dragon_has_hexproof_with_four_artifacts() {
    for (artifacts, hexproof) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[SHIMMER_DRAGON])
            .battlefield(P0, &vec![SOL_RING; artifacts])
            .battlefield(P1, &[SOL_RING; 5])
            .build();
        let dragon = s.find_on_battlefield(P0, &SHIMMER_DRAGON).unwrap();
        assert!(s.has_keyword(dragon, Keyword::Flying));
        assert_eq!(
            s.has_keyword(dragon, Keyword::Hexproof),
            hexproof,
            "{artifacts} artifacts (an opponent's don't count)"
        );
    }
}

#[test]
fn shimmer_dragon_taps_two_artifacts_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIMMER_DRAGON, SOL_RING, MIND_STONE])
        .battlefield(P1, &[SOL_RING])
        .unknown_library(P0, 3)
        .build();
    let dragon = s.find_on_battlefield(P0, &SHIMMER_DRAGON).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let theirs = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let index = ability_index(&s, dragon, "Draw a card");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, dragon, index, vec![], tap(vec![ring])).is_err());
    assert!(activate(&s, P0, dragon, index, vec![], tap(vec![ring, theirs])).is_err());
    let s = resolve_top(&activate(&s, P0, dragon, index, vec![], tap(vec![ring, stone])).unwrap());
    assert!(s.object(ring).unwrap().tapped && s.object(stone).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Workshop Elders: "Artifact creatures you control have flying. At the
/// beginning of combat on your turn, you may have target noncreature artifact
/// you control become a 0/0 artifact creature. If you do, put four +1/+1
/// counters on it."
#[test]
fn workshop_elders_gives_your_artifact_creatures_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[WORKSHOP_ELDERS, CLOCKWORK_SERVANT, BEAR_CUB])
        .battlefield(P1, &[CLOCKWORK_SERVANT])
        .build();
    let mine = s.find_on_battlefield(P0, &CLOCKWORK_SERVANT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &CLOCKWORK_SERVANT).unwrap();
    assert!(s.has_keyword(mine, Keyword::Flying));
    assert!(!s.has_keyword(cub, Keyword::Flying));
    assert!(!s.has_keyword(theirs, Keyword::Flying));
}

#[test]
fn workshop_elders_animates_a_noncreature_artifact_at_the_beginning_of_combat() {
    for (accept, creature) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[WORKSHOP_ELDERS, SOL_RING, CLOCKWORK_SERVANT])
            .build();
        let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
        let servant = s.find_on_battlefield(P0, &CLOCKWORK_SERVANT).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        assert_eq!(s.turn.step, Step::BeginningOfCombat);
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(servant)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "only a noncreature artifact"
        );
        let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(accept));
        assert_eq!(
            s.characteristics(ring).unwrap().is_creature(),
            creature,
            "{accept}"
        );
        if accept {
            assert_eq!(s.power(ring), Some(4));
            assert!(s.has_keyword(ring, Keyword::Flying));
        }
    }
}

// ----- Exact wording and rulings -------------------------------------------------------------

/// Sage of the Falls: a Human really doesn't trigger it (a vanilla Human, so
/// nothing else is waiting on a choice).
#[test]
fn fx_sage_of_the_falls_ignores_a_human_entering() {
    let human = CardDefinition::creature(
        OracleId::new("fx-human"),
        "Plain Human",
        "{0}",
        &["Human"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_THE_FALLS])
        .card_in_hand(P0, human)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("fx-human"),
        vec![],
        Payment::default(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Plain Human").is_some());
    assert!(s.stack.is_empty(), "no loot trigger");
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Folio of Fancies: neither player discards at cleanup, the controller
/// included.
#[test]
fn fx_folio_of_fancies_lets_both_players_keep_their_hands_through_cleanup() {
    let s = Scenario::new()
        .battlefield(P0, &[FOLIO_OF_FANCIES])
        .unknown_hand(P0, 9)
        .unknown_hand(P1, 9)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .build();
    // P0's own cleanup (turn 1), then P1's whole turn including cleanup.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.player(P0).hand.len(), 9, "P0 kept them at their cleanup");
    assert_eq!(s.player(P1).hand.len(), 10, "P1 kept them at theirs");
}

/// Didn't Say Please: a spell that can't be countered is still a legal
/// target, and its controller still mills three.
#[test]
fn fx_didnt_say_please_mills_for_a_spell_that_can_t_be_countered() {
    let stubborn = CardDefinition::creature(
        OracleId::new("fx-stubborn"),
        "Stubborn",
        "{0}",
        &["Bear"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )));
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P1, stubborn)
        .hand(P0, &[DIDNT_SAY_PLEASE])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .library(P1, &[ISLAND; 5])
        .build();
    let s = cast(
        &s,
        P1,
        &OracleId::new("fx-stubborn"),
        vec![],
        Payment::default(),
    );
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &DIDNT_SAY_PLEASE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let mut s = s;
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(
        s.find_on_battlefield_named(P1, "Stubborn").is_some(),
        "not countered"
    );
    assert_eq!(s.player(P1).library.len(), 2, "but still milled");
}
