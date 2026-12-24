//! Behaviour tests for the black Lorwyn Eclipsed (ECL) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Twilight Diviner: creatures entering together from a graveyard trigger
/// it once, making a token copy of the one chosen among them; a creature
/// cast from a hand doesn't; and it triggers only once each turn.
#[test]
fn twilight_diviner_copies_one_of_the_returned_creatures() {
    let raise = |id: &str| {
        CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                ),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[TWILIGHT_DIVINER])
        .graveyard(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .card_in_hand(P0, raise("Raise"))
        .card_in_hand(P0, raise("Raise Again"))
        .build();
    let from_hand = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let cast_bear =
        resolve_top(&cast_from(&s, P0, from_hand, vec![], Payment::from_pool()).unwrap());
    assert!(cast_bear.stack.is_empty(), "cast from a hand");

    let raise_it = |s: &GameState, id: &str| {
        let card = s.find_in_hand_named(P0, id).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = raise_it(&s, "Raise");
    assert_eq!(s.stack.len(), 1, "once for both");
    let s = resolve_top(&s);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    let lions_now = s
        .permanents()
        .filter(|o| o.card.name == "Savannah Lions")
        .count();
    assert_eq!(lions_now, 2, "a token copy of the chosen one");

    let s = Scenario::new().graveyard(P0, &[BEAR_CUB]).add_to(&s);
    let s = raise_it(&s, "Raise Again");
    assert!(s.stack.is_empty(), "only once each turn");
}

/// Requiting Hex: "As an additional cost to cast this spell, you may
/// blight 1. Destroy target creature with mana value 2 or less. If this
/// spell's additional cost was paid, you gain 2 life."
#[test]
fn requiting_hex_destroys_and_gains_life_if_blighted() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[REQUITING_HEX])
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let life = s.player(P0).life;
    let blighted = Payment {
        additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Blight(angel)],
        ..Payment::tap(&[swamp])
    };
    let b = resolve_top(&cast(
        &s,
        P0,
        &REQUITING_HEX,
        vec![Target::Object(cub)],
        blighted,
    ));
    assert!(b.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(
        b.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!(b.player(P0).life, life + 2);

    let n = resolve_top(&cast(
        &s,
        P0,
        &REQUITING_HEX,
        vec![Target::Object(cub)],
        Payment::tap(&[swamp]),
    ));
    assert!(n.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(n.player(P0).life, life);
    assert!(
        try_cast(
            &s,
            P0,
            &REQUITING_HEX,
            vec![Target::Object(angel)],
            Payment::tap(&[swamp])
        )
        .is_err(),
        "Serra Angel's mana value is 5"
    );
}

/// Grub, Storied Matriarch: as she enters, up to one target Goblin card
/// returns from your graveyard to your hand.
#[test]
fn grub_returns_a_goblin_card_as_she_enters() {
    let s = Scenario::new()
        .hand(P0, &[GRUB_STORIED_MATRIARCH_GRUB_NOTORIOUS_AUNTIE])
        .graveyard(P0, &[COURAGEOUS_GOBLIN, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRUB_STORIED_MATRIARCH_GRUB_NOTORIOUS_AUNTIE,
        vec![],
        Payment::from_pool(),
    ));
    let goblin = s.find_in_graveyard(P0, &COURAGEOUS_GOBLIN).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(goblin)]));
    assert!(s.find_in_hand(P0, &COURAGEOUS_GOBLIN).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Grub, Notorious Auntie: attacking, you may blight 1; the blighted
/// creature's token copy enters tapped and attacking (it never becomes
/// tapped or attacked) and is sacrificed at the beginning of the end step.
#[test]
fn grub_makes_a_tapped_and_attacking_copy_of_the_blighted_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[GRUB_STORIED_MATRIARCH_GRUB_NOTORIOUS_AUNTIE])
        .battlefield(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let grub = s
        .find_on_battlefield(P0, &GRUB_STORIED_MATRIARCH_GRUB_NOTORIOUS_AUNTIE)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&attack(&s, P0, &[grub], P1));
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    let token = s
        .permanents()
        .find(|o| o.card.is_token)
        .expect("a token copy");
    assert_eq!(token.card.name, "Serra Angel");
    assert!(token.tapped && token.is_attacking());
    let token = token.id;
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20 - 2 - 4, "Grub and the token");
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.object(token).is_none(), "sacrificed");
}

/// Taster of Wares: "When this creature enters, target opponent reveals X
/// cards from their hand, where X is the number of Goblins you control. You
/// choose one of those cards. That player exiles it. If an instant or
/// sorcery card is exiled this way, you may cast it for as long as you
/// control this creature, and mana of any type can be spent to cast that
/// spell."
#[test]
fn taster_of_wares_exiles_a_revealed_card_you_may_cast() {
    let goblin = CardDefinition::creature(
        OracleId::new("test-goblin"),
        "Goblin",
        "{R}",
        &["Goblin"],
        1,
        1,
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::White, 1)
        .hand(P0, &[TASTER_OF_WARES])
        .permanent(P0, goblin)
        .hand(P1, &[LIGHTNING_BOLT, FOREST, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TASTER_OF_WARES,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    // Two Goblins: the opponent reveals two cards of their choice.
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "X is 2"
    );
    let s = choose(&s, P1, vec![bolt, forest]);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "one of the revealed cards"
    );
    let s = choose(&s, P0, vec![bolt]);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    // Mana of any type: white pays for {R}.
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Auntie's Sentence, first mode: "Target opponent reveals their hand. You
/// choose a nonland permanent card from it. That player discards that
/// card."
#[test]
fn aunties_sentence_takes_a_nonland_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[AUNTIES_SENTENCE])
        .hand(P1, &[SERRA_ANGEL, LIGHTNING_BOLT, PLAINS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &AUNTIES_SENTENCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let plains = s.find_in_hand(P1, &PLAINS).unwrap();
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    for refused in [bolt, plains] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![refused],
                },
                &ApplyFlags::NONE,
            )
            .is_err(),
            "not a nonland permanent card"
        );
    }
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// Auntie's Sentence, second mode: "Target creature gets -2/-2 until end of
/// turn."
#[test]
fn aunties_sentence_shrinks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[AUNTIES_SENTENCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &AUNTIES_SENTENCE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
}

/// Barbed Bloodletter: "Flash"; "When this Equipment enters, attach it to
/// target creature you control. That creature gains wither until end of
/// turn."; "Equipped creature gets +1/+2."
#[test]
fn barbed_bloodletter_attaches_and_grants_wither() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BARBED_BLOODLETTER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Flash: on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARBED_BLOODLETTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        targets_refused_by(&s, P0, vec![Target::Object(angel)]),
        "a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let bloodletter = s.find_on_battlefield(P0, &BARBED_BLOODLETTER).unwrap();
    assert_eq!(s.object(bloodletter).unwrap().attached_to, Some(cub));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Wither));
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert!(!s.has_keyword(cub, Keyword::Wither), "until end of turn");
    assert_eq!(s.power(cub), Some(3));
}

/// Whether `player` choosing these targets for the pending trigger is
/// refused.
fn targets_refused_by(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Bile-Vial Boggart: "When this creature dies, put a -1/-1 counter on up
/// to one target creature."
#[test]
fn bile_vial_boggart_puts_a_counter_as_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BILE_VIAL_BOGGART])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let boggart = s.find_on_battlefield(P0, &BILE_VIAL_BOGGART).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(boggart)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BILE_VIAL_BOGGART).is_some());
    // Up to one: none is fine.
    let none = choose_targets(&s, P0, vec![]);
    let none = if none.stack.is_empty() {
        none
    } else {
        resolve_top(&none)
    };
    assert_eq!(
        none.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
}

/// Bitterbloom Bearer: "Flash"; "Flying"; "At the beginning of your upkeep,
/// you lose 1 life and create a 1/1 blue and black Faerie creature token
/// with flying."
#[test]
fn bitterbloom_bearer_makes_a_faerie_each_upkeep_for_a_life() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[BITTERBLOOM_BEARER])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    let faerie = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token)
        .expect("a Faerie token")
        .id;
    let chars = s.characteristics(faerie).unwrap();
    assert_eq!(chars.name, "Faerie Token");
    assert_eq!(chars.colors, vec![Color::Blue, Color::Black]);
    assert!(s.has_keyword(faerie, Keyword::Flying));
}

/// Blight Rot: "Put four -1/-1 counters on target creature."
#[test]
fn blight_rot_puts_four_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BLIGHT_ROT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLIGHT_ROT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "a 4/4 dies"
    );
}

/// Blighted Blackthorn: "Whenever this creature enters or attacks, you may
/// blight 2. If you do, you draw a card and lose 1 life."
#[test]
fn blighted_blackthorn_blights_to_draw_as_it_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[BLIGHTED_BLACKTHORN])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BLIGHTED_BLACKTHORN,
        vec![],
        Payment::from_pool(),
    )));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 0);
    assert_eq!(declined.player(P0).life, 20);
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn blighted_blackthorn_blights_to_draw_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLIGHTED_BLACKTHORN])
        .library(P0, &[FOREST, FOREST])
        .build();
    let thorn = s.find_on_battlefield(P0, &BLIGHTED_BLACKTHORN).unwrap();
    let s = resolve_top(&attack(&s, P0, &[thorn], P1));
    let s = choose(&s, P0, vec![thorn]);
    assert_eq!((s.power(thorn), s.toughness(thorn)), (Some(1), Some(5)));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Bloodline Bidding: "Convoke"; "Choose a creature type. Return all
/// creature cards of the chosen type from your graveyard to the
/// battlefield." A changeling card is every type in the graveyard too.
#[test]
fn bloodline_bidding_returns_every_creature_card_of_the_chosen_type() {
    let s = Scenario::new()
        .graveyard(P0, &[LLANOWAR_ELVES, COURAGEOUS_GOBLIN, GRAVESHIFTER])
        .graveyard(P1, &[GLISTENER_ELF])
        .hand(P0, &[BLOODLINE_BIDDING])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLOODLINE_BIDDING,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Elf");
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P0, &GRAVESHIFTER).is_some());
    assert!(s.find_in_graveyard(P0, &COURAGEOUS_GOBLIN).is_some());
    assert!(
        s.find_in_graveyard(P1, &GLISTENER_ELF).is_some(),
        "only your graveyard"
    );
}

/// The Goblin tokens player 0 controls.
fn boggart_mischief_goblins(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Goblin Token")
        .count()
}

/// Boggart Mischief: "When this enchantment enters, you may blight 1. If
/// you do, create two 1/1 black and red Goblin creature tokens."
#[test]
fn boggart_mischief_blights_for_two_goblins() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[BOGGART_MISCHIEF])
        .mana(P0, ManaType::Black, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BOGGART_MISCHIEF,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(boggart_mischief_goblins(&choose(&s, P0, vec![])), 0);
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(boggart_mischief_goblins(&s), 2);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
}

/// Boggart Mischief: "Whenever a Goblin creature you control dies, each
/// opponent loses 1 life and you gain 1 life."
#[test]
fn boggart_mischief_drains_when_a_goblin_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BOGGART_MISCHIEF, COURAGEOUS_GOBLIN, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let goblin = s.find_on_battlefield(P0, &COURAGEOUS_GOBLIN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "not a Goblin");
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(goblin)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Boggart Prankster: "Whenever you attack, target attacking Goblin you
/// control gets +1/+0 until end of turn."
#[test]
fn boggart_prankster_pumps_an_attacking_goblin() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BOGGART_PRANKSTER, BEAR_CUB])
        .build();
    let prankster = s.find_on_battlefield(P0, &BOGGART_PRANKSTER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[prankster, cub], P1);
    assert!(
        targets_refused_by(&s, P0, vec![Target::Object(cub)]),
        "not a Goblin"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(prankster)]));
    assert_eq!(s.power(prankster), Some(2));
}

/// Bogslither's Embrace: "As an additional cost to cast this spell, blight
/// 1 or pay {3}. Exile target creature."
#[test]
fn bogslithers_embrace_exiles_for_a_blight_or_three_more_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BOGSLITHERS_EMBRACE])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let blighted = Payment {
        additional: vec![AdditionalCost::Blight(angel)],
        ..Payment::tap(&swamps[..2])
    };
    let b = resolve_top(&cast(
        &s,
        P0,
        &BOGSLITHERS_EMBRACE,
        vec![Target::Object(cub)],
        blighted,
    ));
    assert_eq!(b.object(exiled(&b, &BEAR_CUB)).unwrap().zone, Zone::Exile);
    assert_eq!(
        b.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert!(
        try_cast(
            &s,
            P0,
            &BOGSLITHERS_EMBRACE,
            vec![Target::Object(cub)],
            Payment::tap(&swamps[..4])
        )
        .is_err(),
        "{{3}} more"
    );
    let paid = resolve_top(&cast(
        &s,
        P0,
        &BOGSLITHERS_EMBRACE,
        vec![Target::Object(cub)],
        Payment::tap(&swamps),
    ));
    assert!(
        paid.exile
            .iter()
            .any(|id| paid.object(*id).unwrap().card.name == "Bear Cub")
    );
    assert_eq!(
        paid.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
}

/// Champion of the Weird: "As an additional cost to cast this spell, behold
/// a Goblin and exile it."; "Pay 1 life, Blight 2: Target opponent blights
/// 2. Activate only as a sorcery."; "When this creature leaves the
/// battlefield, return the exiled card to its owner's hand."
#[test]
fn champion_of_the_weird_beholds_blights_and_returns_the_goblin() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(
            P0,
            &[
                CHAMPION_OF_THE_WEIRD,
                COURAGEOUS_GOBLIN,
                BOGSLITHERS_EMBRACE,
            ],
        )
        .mana(P0, ManaType::Black, 9)
        .build();
    let goblin = s.find_in_hand(P0, &COURAGEOUS_GOBLIN).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(&s, P0, &CHAMPION_OF_THE_WEIRD, vec![], Payment::from_pool()).is_err(),
        "must behold a Goblin"
    );
    let beheld = Payment {
        additional: vec![AdditionalCost::Behold(goblin)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &CHAMPION_OF_THE_WEIRD, vec![], beheld));
    assert_eq!(
        s.object(exiled(&s, &COURAGEOUS_GOBLIN)).unwrap().zone,
        Zone::Exile
    );
    let champion = s.find_on_battlefield(P0, &CHAMPION_OF_THE_WEIRD).unwrap();
    let index = ability_index(&s, champion, "Target opponent blights 2");
    let payment = Payment {
        additional: vec![AdditionalCost::Blight(champion)],
        ..Payment::from_pool()
    };
    let s =
        resolve_top(&activate(&s, P0, champion, index, vec![Target::Player(P1)], payment).unwrap());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(
        (s.power(champion), s.toughness(champion)),
        (Some(3), Some(3))
    );
    let s = choose(&s, P1, vec![angel]);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
    // It leaves: the beheld Goblin returns to its owner's hand.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BOGSLITHERS_EMBRACE,
        vec![Target::Object(champion)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &COURAGEOUS_GOBLIN).is_some());
}

/// Creakwood Safewright: "This creature enters with three -1/-1 counters
/// on it."
#[test]
fn creakwood_safewright_enters_with_three_counters() {
    let s = Scenario::new()
        .hand(P0, &[CREAKWOOD_SAFEWRIGHT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CREAKWOOD_SAFEWRIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let safewright = s.find_on_battlefield(P0, &CREAKWOOD_SAFEWRIGHT).unwrap();
    assert_eq!(
        (s.power(safewright), s.toughness(safewright)),
        (Some(2), Some(2))
    );
}

/// Creakwood Safewright: "At the beginning of your end step, if there is an
/// Elf card in your graveyard and this creature has a -1/-1 counter on it,
/// remove a -1/-1 counter from this creature."
#[test]
fn creakwood_safewright_sheds_a_counter_with_an_elf_in_your_graveyard() {
    let at_end = |elf: bool, counters: u32| {
        let sc = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[CREAKWOOD_SAFEWRIGHT])
            .graveyard(P0, &[if elf { LLANOWAR_ELVES } else { BEAR_CUB }])
            .graveyard(P1, &[GLISTENER_ELF]);
        let sc = if counters > 0 {
            sc.counters(
                P0,
                &CREAKWOOD_SAFEWRIGHT,
                CounterKind::MinusOneMinusOne,
                counters,
            )
        } else {
            sc
        };
        advance_until(&sc.build(), |s| {
            s.turn.step == Step::End || s.turn.step == Step::Cleanup
        })
    };
    let s = at_end(true, 3);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let safewright = s.find_on_battlefield(P0, &CREAKWOOD_SAFEWRIGHT).unwrap();
    assert_eq!(
        s.object(safewright)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
    assert!(at_end(false, 3).stack.is_empty(), "an Elf card in yours");
    assert!(at_end(true, 0).stack.is_empty(), "no -1/-1 counter");
}

/// Darkness Descends: "Put two -1/-1 counters on each creature."
#[test]
fn darkness_descends_puts_two_counters_on_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[DARKNESS_DESCENDS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARKNESS_DESCENDS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
}

/// Dawnhand Dissident: "{T}, Blight 1: Surveil 1."
#[test]
fn dawnhand_dissident_blights_to_surveil() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNHAND_DISSIDENT, SERRA_ANGEL])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let dissident = s.find_on_battlefield(P0, &DAWNHAND_DISSIDENT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, dissident, "Surveil 1");
    let payment = Payment {
        additional: vec![AdditionalCost::Blight(angel)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, dissident, index, vec![], payment).unwrap());
    assert!(s.object(dissident).unwrap().tapped);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Dawnhand Dissident: "{T}, Blight 2: Exile target card from a graveyard.";
/// "During your turn, you may cast creature spells from among cards you own
/// exiled with this creature by removing three counters from among
/// creatures you control in addition to paying their other costs."
#[test]
fn dawnhand_dissident_exiles_and_casts_your_creature_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWNHAND_DISSIDENT, SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 2)
        .build();
    let dissident = s.find_on_battlefield(P0, &DAWNHAND_DISSIDENT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let elves = s.find_in_graveyard(P1, &LLANOWAR_ELVES).unwrap();
    let index = ability_index(&s, dissident, "Exile target card");
    let payment = Payment {
        additional: vec![AdditionalCost::Blight(angel)],
        ..Payment::default()
    };
    let exile_it = |target: ObjectId| {
        resolve_top(
            &activate(
                &s,
                P0,
                dissident,
                index,
                vec![Target::Object(target)],
                payment.clone(),
            )
            .unwrap(),
        )
    };
    let remove_three = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            angel,
            CounterKind::MinusOneMinusOne,
            3,
        )])],
        ..Payment::from_pool()
    };

    // An opponent's card is exiled, but it isn't yours to cast.
    let theirs = exile_it(elves);
    let elves = exiled(&theirs, &LLANOWAR_ELVES);
    assert!(cast_from(&theirs, P0, elves, vec![], remove_three.clone()).is_err());

    let s = exile_it(cub);
    let cub = exiled(&s, &BEAR_CUB);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        3
    );
    assert!(
        cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err(),
        "the three counters are required"
    );
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], remove_three).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
}

/// Dawnhand Eulogist: "Menace"; "When this creature enters, mill three
/// cards. Then if there is an Elf card in your graveyard, each opponent
/// loses 2 life and you gain 2 life."
#[test]
fn dawnhand_eulogist_mills_and_drains_with_an_elf_card() {
    let enter = |library: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[DAWNHAND_EULOGIST])
            .library(P0, library)
            .mana(P0, ManaType::Black, 4)
            .build();
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &DAWNHAND_EULOGIST,
            vec![],
            Payment::from_pool(),
        )))
    };
    let s = enter(&[FOREST, LLANOWAR_ELVES, FOREST, FOREST]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    let s = enter(&[FOREST, FOREST, FOREST, LLANOWAR_ELVES]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 20);
}

/// Dose of Dawnglow: "Return target creature card from your graveyard to
/// the battlefield. Then if it isn't your main phase, blight 2."
#[test]
fn dose_of_dawnglow_reanimates_and_blights_outside_your_main_phase() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[DOSE_OF_DAWNGLOW])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOSE_OF_DAWNGLOW,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.pending.is_none());
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );

    // On an opponent's turn (their main phase isn't yours).
    let s = Scenario::new()
        .active_player(P1)
        .graveyard(P0, &[SERRA_ANGEL])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DOSE_OF_DAWNGLOW])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOSE_OF_DAWNGLOW,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Dream Seizer: "Flying"; "When this creature enters, you may blight 1. If
/// you do, each opponent discards a card."
#[test]
fn dream_seizer_blights_to_make_opponents_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[DREAM_SEIZER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DREAM_SEIZER,
        vec![],
        Payment::from_pool(),
    )));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P1).hand.len(), 1);
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Gloom Ripper: "When this creature enters, target creature you control
/// gets +X/+0 until end of turn and up to one target creature an opponent
/// controls gets -0/-X until end of turn, where X is the number of Elves
/// you control plus the number of Elf cards in your graveyard."
#[test]
fn gloom_ripper_counts_elves_on_the_battlefield_and_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, GLISTENER_ELF])
        .graveyard(P0, &[LLANOWAR_ELVES, FOREST])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[GLOOM_RIPPER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &GLOOM_RIPPER, vec![], Payment::from_pool()));
    // Two Elves you control (the Ripper too) and one Elf card: X is 3.
    let both = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(cub), Target::Object(angel)],
    ));
    assert_eq!((both.power(cub), both.toughness(cub)), (Some(5), Some(2)));
    assert_eq!(
        (both.power(angel), both.toughness(angel)),
        (Some(4), Some(1))
    );
    let one = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(one.power(cub), Some(5));
    assert_eq!(one.toughness(angel), Some(4));
}

/// Gnarlbark Elm: "This creature enters with two -1/-1 counters on it.";
/// "{2}{B}, Remove two counters from this creature: Target creature gets
/// -2/-2 until end of turn. Activate only as a sorcery."
#[test]
fn gnarlbark_elm_spends_its_counters_to_shrink_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GNARLBARK_ELM])
        .mana(P0, ManaType::Black, 6)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &GNARLBARK_ELM, vec![], Payment::from_pool()));
    let elm = s.find_on_battlefield(P0, &GNARLBARK_ELM).unwrap();
    assert_eq!((s.power(elm), s.toughness(elm)), (Some(1), Some(2)));
    let index = ability_index(&s, elm, "Target creature gets -2/-2");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            elm,
            CounterKind::MinusOneMinusOne,
            2,
        )])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, elm, index, vec![Target::Object(cub)], payment).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!((s.power(elm), s.toughness(elm)), (Some(3), Some(4)));
}

/// Graveshifter: "Changeling"; "When this creature enters, you may return
/// target creature card from your graveyard to your hand."
#[test]
fn graveshifter_may_return_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[GRAVESHIFTER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRAVESHIFTER, vec![], Payment::from_pool()));
    let shifter = s.find_on_battlefield(P0, &GRAVESHIFTER).unwrap();
    assert!(s.has_keyword(shifter, Keyword::Changeling));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Gutsplitter Gang: "At the beginning of your first main phase, you may
/// blight 2. If you don't, you lose 3 life."
#[test]
fn gutsplitter_gang_blights_or_costs_three_life() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[GUTSPLITTER_GANG])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .build();
    let gang = s.find_on_battlefield(P0, &GUTSPLITTER_GANG).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P0).life, 17);
    let s = choose(&s, P0, vec![gang]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!((s.power(gang), s.toughness(gang)), (Some(4), Some(4)));
}

/// Heirloom Auntie: "This creature enters with two -1/-1 counters on it."
#[test]
fn heirloom_auntie_enters_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[HEIRLOOM_AUNTIE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEIRLOOM_AUNTIE,
        vec![],
        Payment::from_pool(),
    ));
    let auntie = s.find_on_battlefield(P0, &HEIRLOOM_AUNTIE).unwrap();
    assert_eq!((s.power(auntie), s.toughness(auntie)), (Some(2), Some(2)));
}

/// Heirloom Auntie: "Whenever another creature you control dies, surveil
/// 1, then remove a -1/-1 counter from this creature."
#[test]
fn heirloom_auntie_surveils_and_sheds_a_counter_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[HEIRLOOM_AUNTIE, BEAR_CUB])
        .counters(P0, &HEIRLOOM_AUNTIE, CounterKind::MinusOneMinusOne, 2)
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P0, &[FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let auntie = s.find_on_battlefield(P0, &HEIRLOOM_AUNTIE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    // An opponent's creature dying doesn't trigger it.
    let theirs = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert!(theirs.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(
        s.find_in_graveyard(P0, &FOREST).is_some(),
        "surveilled away"
    );
    assert_eq!(
        s.object(auntie)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!((s.power(auntie), s.toughness(auntie)), (Some(3), Some(3)));
}

/// Iron-Shield Elf: "Discard a card: This creature gains indestructible
/// until end of turn. Tap it."
#[test]
fn iron_shield_elf_discards_for_indestructible_and_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_SHIELD_ELF])
        .hand(P0, &[FOREST])
        .build();
    let elf = s.find_on_battlefield(P0, &IRON_SHIELD_ELF).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let index = ability_index(&s, elf, "Discard a card");
    assert!(
        activate(&s, P0, elf, index, vec![], Payment::default()).is_err(),
        "the discard is a cost"
    );
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, elf, index, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.has_keyword(elf, Keyword::Indestructible));
    assert!(s.object(elf).unwrap().tapped);
}

/// Moonglove Extractor: "Whenever this creature attacks, you draw a card
/// and lose 1 life."
#[test]
fn moonglove_extractor_draws_and_loses_life_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MOONGLOVE_EXTRACTOR])
        .library(P0, &[FOREST, FOREST])
        .build();
    let extractor = s.find_on_battlefield(P0, &MOONGLOVE_EXTRACTOR).unwrap();
    let s = resolve_top(&attack(&s, P0, &[extractor], P1));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Moonshadow with `counters` -1/-1 counters, Scarblade Scout in hand and
/// `library` on top of P0's library: the Scout is cast and its mill trigger
/// resolves.
fn moonshadow_after_scout_mills(counters: u32, library: &[OracleId]) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .battlefield(P0, &[MOONSHADOW])
        .library(P0, library)
        .hand(P0, &[SCARBLADE_SCOUT])
        .mana(P0, ManaType::Black, 2);
    if counters > 0 {
        sc = sc.counters(P0, &MOONSHADOW, CounterKind::MinusOneMinusOne, counters);
    }
    let s = sc.build();
    let shadow = s.find_on_battlefield(P0, &MOONSHADOW).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCARBLADE_SCOUT,
        vec![],
        Payment::from_pool(),
    ));
    (resolve_top(&s), shadow)
}

/// Moonshadow: "This creature enters with six -1/-1 counters on it."
#[test]
fn moonshadow_enters_with_six_counters() {
    let s = Scenario::new()
        .hand(P0, &[MOONSHADOW])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &MOONSHADOW, vec![], Payment::from_pool()));
    let shadow = s.find_on_battlefield(P0, &MOONSHADOW).unwrap();
    assert_eq!((s.power(shadow), s.toughness(shadow)), (Some(1), Some(1)));
    assert!(s.has_keyword(shadow, Keyword::Menace));
}

/// Moonshadow: "Whenever one or more permanent cards are put into your
/// graveyard from anywhere while this creature has a -1/-1 counter on it,
/// remove a -1/-1 counter from this creature." Two cards milled together
/// trigger it once; instants don't; nor does it without a counter.
#[test]
fn moonshadow_sheds_a_counter_when_permanent_cards_hit_your_graveyard() {
    let (s, shadow) = moonshadow_after_scout_mills(6, &[FOREST, BEAR_CUB, FOREST]);
    assert_eq!(s.stack.len(), 1, "once for both cards");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(shadow)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        5
    );
    let (s, _) = moonshadow_after_scout_mills(6, &[LIGHTNING_BOLT, GIANT_GROWTH, FOREST]);
    assert!(s.stack.is_empty(), "no permanent card");
    let (s, _) = moonshadow_after_scout_mills(0, &[FOREST, BEAR_CUB, FOREST]);
    assert!(s.stack.is_empty(), "no -1/-1 counter");
}

/// Mornsong Aria: "Players can't draw cards or gain life."; "At the
/// beginning of each player's draw step, that player loses 3 life, searches
/// their library for a card, puts it into their hand, then shuffles."
#[test]
fn mornsong_aria_replaces_the_draw_with_a_search_for_three_life() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[MORNSONG_ARIA])
        .library(P0, &[FOREST, BEAR_CUB, FOREST])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Draw);
    assert!(s.player(P0).hand.is_empty(), "no draw");
    let s = resolve_top(&s);
    let cub = s.player(P0).library[1];
    let s = choose(&s, P0, vec![cub]);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Mornsong Aria: an opponent's draw step triggers it for them.
#[test]
fn mornsong_aria_triggers_on_each_players_draw_step() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Upkeep)
        .battlefield(P0, &[MORNSONG_ARIA])
        .library(P1, &[FOREST, BEAR_CUB])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let cub = s.player(P1).library[1];
    let s = choose(&s, P1, vec![cub]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Mornsong Aria: "Players can't ... gain life."
#[test]
fn mornsong_aria_stops_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[MORNSONG_ARIA])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .hand(P0, &[RADIANT_STRIKE])
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RADIANT_STRIKE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Mudbutton Cursetosser: "As an additional cost to cast this spell,
/// behold a Goblin or pay {2}."
#[test]
fn mudbutton_cursetosser_beholds_a_goblin_or_costs_two_more() {
    let s = Scenario::new()
        .hand(P0, &[MUDBUTTON_CURSETOSSER, COURAGEOUS_GOBLIN])
        .mana(P0, ManaType::Black, 1)
        .build();
    let goblin = s.find_in_hand(P0, &COURAGEOUS_GOBLIN).unwrap();
    assert!(
        try_cast(&s, P0, &MUDBUTTON_CURSETOSSER, vec![], Payment::from_pool()).is_err(),
        "neither beheld nor paid"
    );
    let beheld = Payment {
        additional: vec![AdditionalCost::Behold(goblin)],
        ..Payment::from_pool()
    };
    let s2 = resolve_top(&cast(&s, P0, &MUDBUTTON_CURSETOSSER, vec![], beheld));
    assert!(s2.find_on_battlefield(P0, &MUDBUTTON_CURSETOSSER).is_some());
    assert!(s2.find_in_hand(P0, &COURAGEOUS_GOBLIN).is_some());
    let s = Scenario::new()
        .hand(P0, &[MUDBUTTON_CURSETOSSER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MUDBUTTON_CURSETOSSER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MUDBUTTON_CURSETOSSER).is_some());
}

/// Mudbutton Cursetosser: "This creature can't block."
#[test]
fn mudbutton_cursetosser_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MUDBUTTON_CURSETOSSER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let tosser = s.find_on_battlefield(P0, &MUDBUTTON_CURSETOSSER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: tosser,
                attacker: cub,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

/// Mudbutton Cursetosser: "When this creature dies, destroy target creature
/// an opponent controls with power 2 or less."
#[test]
fn mudbutton_cursetosser_destroys_a_small_creature_as_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MUDBUTTON_CURSETOSSER])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let tosser = s.find_on_battlefield(P0, &MUDBUTTON_CURSETOSSER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(tosser)],
        Payment::from_pool(),
    ));
    let too_big = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(angel)],
        },
        &ApplyFlags::NONE,
    );
    assert!(too_big.is_err(), "Serra Angel's power is 4");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Nameless Inversion: "Changeling"; "Target creature gets +3/-3 and loses
/// all creature types until end of turn."
#[test]
fn nameless_inversion_pumps_shrinks_and_strips_creature_types() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[NAMELESS_INVERSION, NAMELESS_INVERSION])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAMELESS_INVERSION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(7), Some(1)));
    assert!(s.characteristics(angel).unwrap().subtypes.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAMELESS_INVERSION,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Nightmare Sower: "Whenever you cast a spell during an opponent's turn,
/// put a -1/-1 counter on up to one target creature."
#[test]
fn nightmare_sower_puts_a_counter_when_you_cast_on_their_turn() {
    let on_turn = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[NIGHTMARE_SOWER, BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[GIANT_GROWTH])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = on_turn(P0);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mine = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(mine.stack.len(), 1, "not during your own turn");

    let s = on_turn(P1);
    let sower = s.find_on_battlefield(P0, &NIGHTMARE_SOWER).unwrap();
    assert!(s.has_keyword(sower, Keyword::Flying));
    assert!(s.has_keyword(sower, Keyword::Lifelink));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
}

/// Perfect Intimidation: "Choose one or both — • Target opponent exiles two
/// cards from their hand. • Remove all counters from target creature."
#[test]
fn perfect_intimidation_exiles_two_cards_and_removes_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 2)
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[FOREST, BEAR_CUB, OPT])
        .hand(P0, &[PERFECT_INTIMIDATION])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let cub = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &PERFECT_INTIMIDATION).unwrap();
    let both = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Player(P1), Target::Object(angel)])
            .modes(vec![0, 1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let both = choose(&resolve_top(&both), P1, vec![forest, cub]);
    assert_eq!(both.player(P1).hand.len(), 1);
    assert_eq!(both.exile.len(), 2);
    let angel_now = both.object(angel).unwrap();
    assert_eq!(angel_now.counter(&CounterKind::MinusOneMinusOne), 0);
    assert_eq!(angel_now.counter(&CounterKind::PlusOnePlusOne), 0);

    let one = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(angel)])
            .modes(vec![1])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let one = resolve_top(&one);
    assert_eq!(one.player(P1).hand.len(), 3);
    assert_eq!((one.power(angel), one.toughness(angel)), (Some(4), Some(4)));
}

/// Retched Wretch: "When this creature dies, if it had a -1/-1 counter on
/// it, return it to the battlefield under its owner's control and it loses
/// all abilities."
#[test]
fn retched_wretch_returns_without_abilities_if_it_had_a_counter() {
    let bolted = |counters: u32| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[RETCHED_WRETCH])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1);
        if counters > 0 {
            sc = sc.counters(P0, &RETCHED_WRETCH, CounterKind::MinusOneMinusOne, counters);
        }
        let s = sc.build();
        let wretch = s.find_on_battlefield(P0, &RETCHED_WRETCH).unwrap();
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(wretch)],
            Payment::from_pool(),
        ))
    };
    let s = bolted(0);
    assert!(s.stack.is_empty(), "no -1/-1 counter");
    assert!(s.find_in_graveyard(P0, &RETCHED_WRETCH).is_some());

    let s = resolve_top(&bolted(1));
    let wretch = s.find_on_battlefield(P0, &RETCHED_WRETCH).unwrap();
    assert_eq!((s.power(wretch), s.toughness(wretch)), (Some(4), Some(2)));
    assert!(s.characteristics(wretch).unwrap().abilities.is_empty());
}

/// Scarblade Scout: "Lifelink"; "When this creature enters, mill two
/// cards."
#[test]
fn scarblade_scout_mills_two_as_it_enters() {
    let s = Scenario::new()
        .library(P0, &[FOREST, BEAR_CUB, FOREST])
        .hand(P0, &[SCARBLADE_SCOUT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SCARBLADE_SCOUT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    let scout = s.find_on_battlefield(P0, &SCARBLADE_SCOUT).unwrap();
    assert!(s.has_keyword(scout, Keyword::Lifelink));
}

/// Scarblade's Malice: "Target creature you control gains deathtouch and
/// lifelink until end of turn. When that creature dies this turn, create a
/// 2/2 black and green Elf creature token."
#[test]
fn scarblades_malice_grants_and_leaves_an_elf_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SCARBLADES_MALICE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SCARBLADES_MALICE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCARBLADES_MALICE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
    assert!(s.has_keyword(cub, Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let elf = s
        .find_on_battlefield(P0, &mtg_engine::cards::token_ids::ELF_2_2_BLACK_GREEN)
        .unwrap();
    assert_eq!((s.power(elf), s.toughness(elf)), (Some(2), Some(2)));
}

/// Shimmercreep: "Vivid — When this creature enters, each opponent loses X
/// life and you gain X life, where X is the number of colors among
/// permanents you control."
#[test]
fn shimmercreep_drains_for_each_color_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[SHIMMERCREEP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SHIMMERCREEP,
        vec![],
        Payment::from_pool(),
    )));
    // White, green and black.
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Unbury: "Choose one — • Return target creature card from your graveyard
/// to your hand. • Return two target creature cards that share a creature
/// type from your graveyard to your hand."
#[test]
fn unbury_returns_one_creature_card_or_two_sharing_a_type() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, LLANOWAR_ELVES, IRON_SHIELD_ELF])
        .hand(P0, &[UNBURY])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let iron = s.find_in_graveyard(P0, &IRON_SHIELD_ELF).unwrap();
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &UNBURY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(one.find_in_hand(P0, &BEAR_CUB).is_some());
    let card = s.find_in_hand(P0, &UNBURY).unwrap();
    let two = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.into_iter().map(Target::Object).collect())
                .mode(Some(1))
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(two(vec![cub, elves]).is_err(), "a Bear and an Elf");
    let s = resolve_top(&two(vec![elves, iron]).unwrap());
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_hand(P0, &IRON_SHIELD_ELF).is_some());
}

/// Taster of Wares: "the number of Goblins you control" counts Goblin
/// permanents, a noncreature changeling artifact too.
#[test]
fn taster_of_wares_counts_noncreature_goblins() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[TASTER_OF_WARES])
        .battlefield(P0, &[FIRDOCH_CORE])
        .hand(P1, &[LIGHTNING_BOLT, FOREST, BEAR_CUB])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TASTER_OF_WARES,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "X is 2: the Taster and the Core"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![bolt, forest]
            },
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}
