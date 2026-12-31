//! Behaviour tests for the multicolored March of the Machine: The Aftermath
//! (MAT) cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Niv-Mizzet, Supreme: "Each instant and sorcery card in your graveyard
/// that's exactly two colors has jump-start." A two-color instant is cast
/// from the graveyard with a discard and then exiled; a three-color sorcery
/// and a monocolored instant aren't.
#[test]
fn niv_mizzet_supreme_gives_two_color_spells_jump_start() {
    let s = Scenario::new()
        .battlefield(P0, &[NIV_MIZZET_SUPREME])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[MORTIFY, MAMMOTH_BELLOW, LIGHTNING_BOLT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mortify = s.find_in_graveyard(P0, &MORTIFY).unwrap();
    let bellow = s.find_in_graveyard(P0, &MAMMOTH_BELLOW).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let discarding = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, bellow, vec![], discarding.clone()).is_err());
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], discarding.clone()).is_err());
    assert!(
        cast_from(
            &s,
            P0,
            mortify,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "the discard is required"
    );
    let s =
        resolve_top(&cast_from(&s, P0, mortify, vec![Target::Object(cub)], discarding).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &MORTIFY).is_none());
    // Exiled as it left the stack (the lookup panics otherwise).
    exiled(&s, &MORTIFY);
}

/// Niv-Mizzet, Supreme: "Flying, hexproof from monocolored".
#[test]
fn niv_mizzet_supreme_has_hexproof_from_monocolored() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NIV_MIZZET_SUPREME])
        .hand(P1, &[LIGHTNING_BOLT, MORTIFY])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Black, 2)
        .build();
    let niv = s.find_on_battlefield(P0, &NIV_MIZZET_SUPREME).unwrap();
    assert!(s.has_keyword(niv, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(niv)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &MORTIFY,
        vec![Target::Object(niv)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &NIV_MIZZET_SUPREME).is_none());
}

/// Rocco, Street Chef: "At the beginning of your end step, each player
/// exiles the top card of their library. Until your next end step, each
/// player may play the card they exiled this way." The opponent's card is
/// still playable on their own turn, until Rocco's controller's next end
/// step. "Whenever a player plays a land from exile or casts a spell from
/// exile, you put a +1/+1 counter on target creature and create a Food
/// token."
#[test]
fn rocco_street_chef_shares_the_top_cards_until_your_next_end_step() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[ROCCO_STREET_CHEF])
        .library(P0, &[FOREST, ISLAND, ISLAND, ISLAND])
        .library(P1, &[GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND])
        .build();
    let rocco = s.find_on_battlefield(P0, &ROCCO_STREET_CHEF).unwrap();
    let s = through_end_step(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let forest = exiled(&s, &FOREST);
    assert!(
        s.play_permissions
            .iter()
            .any(|p| p.card == bears && p.player == P1)
    );
    assert!(
        s.play_permissions
            .iter()
            .any(|p| p.card == forest && p.player == P0)
    );

    // P1 casts the Bears from exile on their own turn: Rocco triggers.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let s = Scenario::new().mana(P1, ManaType::Green, 2).add_to(&s);
    let s = cast_from(&s, P1, bears, vec![], Payment::from_pool()).unwrap();
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(rocco)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(
        s.object(rocco)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(
        s.find_on_battlefield_named(P0, "Food Token").is_some(),
        "you create the Food"
    );

    // P0's Forest is still playable on P0's next turn, until its end step.
    let s = advance_until(&resolve_top(&s), |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(s.play_permissions.iter().any(|p| p.card == forest));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::End);
    assert!(
        !s.play_permissions.iter().any(|p| p.card == forest),
        "ended as Rocco's controller's end step began"
    );
}

/// A plain 1/1 Human, for the cards that care about Humans.
fn test_human() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-human"),
        "Test Human",
        "{W}",
        &["Human"],
        1,
        1,
    )
}

fn has_ward_two(s: &GameState, id: ObjectId) -> bool {
    s.abilities_of(id)
        .iter()
        .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some("Ward {2}")))
}

/// Gold-Forged Thopteryx: "Flying, lifelink" and "Each legendary permanent
/// you control has ward {2}."
#[test]
fn gold_forged_thopteryx_gives_legendary_permanents_ward() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GOLD_FORGED_THOPTERYX,
                TAZRI_STALWART_SURVIVOR,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[TYVAR_THE_BELLICOSE])
        .build();
    let tazri = s.find_on_battlefield(P0, &TAZRI_STALWART_SURVIVOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let thopteryx = s.find_on_battlefield(P0, &GOLD_FORGED_THOPTERYX).unwrap();
    let tyvar = s.find_on_battlefield(P1, &TYVAR_THE_BELLICOSE).unwrap();
    assert!(has_ward_two(&s, tazri));
    assert!(!has_ward_two(&s, bears), "not legendary");
    assert!(!has_ward_two(&s, thopteryx), "not legendary");
    assert!(!has_ward_two(&s, tyvar), "not one you control");
    assert!(s.has_keyword(thopteryx, Keyword::Flying));
    assert!(s.has_keyword(thopteryx, Keyword::Lifelink));
}

/// Jirina, Dauntless General: "When Jirina enters, exile target player's
/// graveyard." and "Sacrifice Jirina: Humans you control gain hexproof and
/// indestructible until end of turn."
#[test]
fn jirina_exiles_a_graveyard_and_protects_humans() {
    let s = Scenario::new()
        .permanent(P0, test_human())
        .hand(P0, &[JIRINA_DAUNTLESS_GENERAL])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &JIRINA_DAUNTLESS_GENERAL,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
    assert!(
        s.find_in_graveyard(P0, &BEAR_CUB).is_some(),
        "only the target player's"
    );
    let jirina = s
        .find_on_battlefield(P0, &JIRINA_DAUNTLESS_GENERAL)
        .unwrap();
    let human = s.find_on_battlefield_named(P0, "Test Human").unwrap();
    let sacrifice = ability_index(&s, jirina, "Sacrifice Jirina");
    let s = resolve_top(&activate(&s, P0, jirina, sacrifice, vec![], Payment::default()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &JIRINA_DAUNTLESS_GENERAL)
            .is_none()
    );
    assert!(s.has_keyword(human, Keyword::Hexproof));
    assert!(s.has_keyword(human, Keyword::Indestructible));
}

/// Sigarda, Font of Blessings: "Other permanents you control have
/// hexproof.", "You may look at the top card of your library any time." and
/// "You may cast Angel spells and Human spells from the top of your library."
#[test]
fn sigarda_gives_hexproof_and_casts_angels_and_humans_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGARDA_FONT_OF_BLESSINGS, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, ELITE_VANGUARD, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sigarda = s
        .find_on_battlefield(P0, &SIGARDA_FONT_OF_BLESSINGS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(
        !s.has_keyword(sigarda, Keyword::Hexproof),
        "other permanents"
    );
    assert!(!s.has_keyword(cub, Keyword::Hexproof), "yours only");
    // The Angel on top can be cast; then the Human; then a Bears can't.
    let angel = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let human = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, human, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &ELITE_VANGUARD).is_some());
    let top = s.player(P0).library[0];
    assert!(
        cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err(),
        "a Bear is neither an Angel nor a Human"
    );
}

/// Drannith Ruins: "{T}: Add {C}." and "{2}, {T}: Put two +1/+1 counters on
/// target non-Human creature that entered this turn."
#[test]
fn drannith_ruins_pumps_a_non_human_that_entered_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DRANNITH_RUINS, GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB, ELITE_VANGUARD])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let old_bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ruins = s.find_on_battlefield(P0, &DRANNITH_RUINS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &ELITE_VANGUARD, vec![], Payment::from_pool()));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let vanguard = s.find_on_battlefield(P0, &ELITE_VANGUARD).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let pump = ability_index(&s, ruins, "Put two");
    for bad in [old_bears, vanguard] {
        assert!(
            activate(
                &s,
                P0,
                ruins,
                pump,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "must be a non-Human that entered this turn"
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ruins,
            pump,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Samut, Vizier of Naktamun: "Whenever a creature you control deals combat
/// damage to a player, if that creature entered this turn, draw a card."
#[test]
fn samut_draws_for_creatures_that_entered_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SAMUT_VIZIER_OF_NAKTAMUN])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAMUT_VIZIER_OF_NAKTAMUN,
        vec![],
        Payment::from_pool(),
    ));
    let samut = s
        .find_on_battlefield(P0, &SAMUT_VIZIER_OF_NAKTAMUN)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, samut], P1);
    let s = advance_until(&s, |s| s.priority.is_some() && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "only Samut entered this turn");
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Feast of the Victorious Dead: "At the beginning of your end step, if one
/// or more creatures died this turn, you gain that much life and distribute
/// that many +1/+1 counters among any number of creatures you control."
#[test]
fn feast_of_the_victorious_dead_gains_life_and_distributes_counters() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                FEAST_OF_THE_VICTORIOUS_DEAD,
                GRIZZLY_BEARS,
                BEAR_CUB,
                SAVANNAH_LIONS,
            ],
        )
        .battlefield(P1, &[SHIVAN_DRAGON, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // No creature died: nothing happens at the end step.
    let quiet = through_end_step(&s);
    assert_eq!(quiet.player(P0).life, 20);
    assert!(quiet.pending.is_none());
    // Your own creature dies to a Lightning Bolt: one creature died.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).life, 21);
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Pia Nalaar, Consul of Revival: "Thopters you control have haste." and
/// "Whenever you play a land from exile or cast a spell from exile, create
/// a 1/1 colorless Thopter artifact creature token with flying." (Markov
/// Baron cast for its madness cost is cast from exile.)
#[test]
fn pia_nalaar_makes_a_thopter_when_you_cast_from_exile() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[PIA_NALAAR_CONSUL_OF_REVIVAL])
        .hand(P0, &[MARKOV_BARON, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let baron = s.find_in_hand(P0, &MARKOV_BARON).unwrap();
    // A spell cast from your hand makes no Thopter.
    let hand_cast = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(hand_cast.stack.len(), 0);
    // Discard the Baron; cast it from exile for its madness cost.
    let discarded = activate(
        &s,
        P0,
        s.find_on_battlefield_named(P0, "Discarder").unwrap(),
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(baron)],
            ..Payment::default()
        },
    )
    .unwrap();
    let in_exile = exiled(&discarded, &MARKOV_BARON);
    let s = resolve_top(&discarded);
    let payment = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, in_exile, vec![], payment).unwrap();
    // Cast trigger above the spell: resolve it, then the Baron.
    let s = resolve_top(&resolve_top(&s));
    let thopters: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Thopter Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(thopters.len(), 1);
    assert!(
        s.has_keyword(thopters[0], Keyword::Haste),
        "Thopters have haste"
    );
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
}

/// The Kenriths' Royal Funeral: "When The Kenriths' Royal Funeral enters,
/// exile up to two target legendary creature cards from your graveyard. You
/// draw X cards and you lose X life, where X is the greatest mana value
/// among cards exiled this way." and "Legendary spells you cast cost {1}
/// less to cast for each card exiled with The Kenriths' Royal Funeral."
#[test]
fn the_kenriths_royal_funeral_exiles_legends_and_cheapens_legendary_spells() {
    let s = Scenario::new()
        .graveyard(
            P0,
            &[
                TYVAR_THE_BELLICOSE,
                SIGARDA_FONT_OF_BLESSINGS,
                GRIZZLY_BEARS,
            ],
        )
        .hand(P0, &[THE_KENRITHS_ROYAL_FUNERAL, TAZRI_STALWART_SURVIVOR])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let tyvar = s.find_in_graveyard(P0, &TYVAR_THE_BELLICOSE).unwrap();
    let sigarda = s.find_in_graveyard(P0, &SIGARDA_FONT_OF_BLESSINGS).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &THE_KENRITHS_ROYAL_FUNERAL,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Not a legendary creature card.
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
    let s = choose_targets(&s, P0, vec![Target::Object(tyvar), Target::Object(sigarda)]);
    let s = resolve_top(&s);
    // X is the greatest mana value: Sigarda's 4.
    assert_eq!(s.player(P0).life, 16);
    assert_eq!(s.player(P0).hand.len(), 1 + 4, "Tazri and four cards");
    // Two cards exiled: Tazri ({2}{W}) costs {W}; the one white mana left.
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAZRI_STALWART_SURVIVOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &TAZRI_STALWART_SURVIVOR)
            .is_some()
    );
}

/// Cosmic Rebirth: "Choose target permanent card in your graveyard. If it
/// has mana value 3 or less, you may put it onto the battlefield. If you
/// don't put it onto the battlefield, put it into your hand. You gain 3
/// life."
#[test]
fn cosmic_rebirth_returns_a_permanent_card_and_gains_life() {
    let build = || {
        Scenario::new()
            .graveyard(P0, &[GRIZZLY_BEARS, SHIVAN_DRAGON, SHOCK])
            .hand(P0, &[COSMIC_REBIRTH])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let dragon = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COSMIC_REBIRTH,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err(),
        "not a permanent card"
    );
    // Mana value 3 or less: the player may put it onto the battlefield...
    let on = resolve_top(&cast(
        &s,
        P0,
        &COSMIC_REBIRTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let on = option(&on, P0, 0);
    assert!(on.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(on.player(P0).life, 23);
    // ...or decline, and it goes to their hand.
    let hand = resolve_top(&cast(
        &s,
        P0,
        &COSMIC_REBIRTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let hand = option(&hand, P0, 1);
    assert!(hand.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // Mana value 6: only to the hand.
    let big = resolve_top(&cast(
        &s,
        P0,
        &COSMIC_REBIRTH,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    ));
    assert!(big.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    assert!(big.find_on_battlefield(P0, &SHIVAN_DRAGON).is_none());
    assert_eq!(big.player(P0).life, 23);
}

/// Campus Renovation: "Return up to one target artifact or enchantment card
/// from your graveyard to the battlefield. Exile the top two cards of your
/// library. Until the end of your next turn, you may play those cards."
#[test]
fn campus_renovation_returns_a_card_and_exiles_two_to_play() {
    let s = Scenario::new()
        .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
        .hand(P0, &[CAMPUS_RENOVATION])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CAMPUS_RENOVATION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not an artifact or enchantment card"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAMPUS_RENOVATION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(
        find_in_library(&s, P0, &ISLAND).is_some(),
        "only two were exiled"
    );
    assert!(exiled(&s, &SHOCK) != forest);
}

/// Danitha, New Benalia's Light: "Vigilance, trample, lifelink" and "Once
/// during each of your turns, you may cast an Aura or Equipment spell from
/// your graveyard."
#[test]
fn danitha_casts_one_aura_or_equipment_from_the_graveyard_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DANITHA_NEW_BENALIAS_LIGHT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[PACIFISM, BASILISK_COLLAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let pacifism = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let collar = s.find_in_graveyard(P0, &BASILISK_COLLAR).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err(),
        "only Auras and Equipment"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            pacifism,
            vec![Target::Object(theirs)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &PACIFISM).is_some());
    assert!(
        cast_from(&s, P0, collar, vec![], Payment::from_pool()).is_err(),
        "once during each of your turns"
    );
}

/// Jolrael, Voice of Zhalfir: "At the beginning of combat on your turn, up
/// to one target land you control becomes an X/X green and blue Bird
/// creature with flying and haste until end of turn, where X is the number
/// of cards in your hand. It's still a land." and "Whenever a land creature
/// you control deals combat damage to a player, draw a card."
#[test]
fn jolrael_animates_a_land_and_draws_when_it_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[JOLRAEL_VOICE_OF_ZHALFIR, FOREST])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat
            && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(forest), Some(3), "three cards in hand");
    assert_eq!(s.toughness(forest), Some(3));
    assert!(s.has_keyword(forest, Keyword::Flying));
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert!(s.characteristics(forest).unwrap().has_type(CardType::Land));
    assert!(s.characteristics(forest).unwrap().has_subtype("Bird"));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[forest], P1);
    let s = advance_until(&s, |s| s.priority.is_some() && !s.stack.is_empty());
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), hand + 1, "a land creature hit");
}

/// Calix, Guided by Fate: "Constellation — Whenever Calix or another
/// enchantment you control enters, put a +1/+1 counter on target creature."
#[test]
fn calix_puts_a_counter_when_an_enchantment_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CALIX_GUIDED_BY_FATE, TRAINING_GROUNDS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Calix entering triggers it, targeting any creature.
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALIX_GUIDED_BY_FATE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let plus = CounterKind::PlusOnePlusOne;
    assert_eq!(s.object(bears).unwrap().counter(&plus), 1);
    // Another enchantment you control entering does too.
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAINING_GROUNDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().counter(&plus), 2);
}

/// Calix, Guided by Fate: "Whenever Calix or an enchanted creature you
/// control deals combat damage to a player, you may create a token that's a
/// copy of a nonlegendary enchantment you control. Do this only once each
/// turn." (Rule 603.2h: once done, it doesn't trigger again that turn.)
#[test]
fn calix_copies_an_enchantment_once_each_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CALIX_GUIDED_BY_FATE,
                SAMUT_VIZIER_OF_NAKTAMUN,
                TRAINING_GROUNDS,
            ],
        )
        .attached(P0, &CRYSTAL_CARAPACE, P0, &SAMUT_VIZIER_OF_NAKTAMUN)
        .build();
    let calix = s.find_on_battlefield(P0, &CALIX_GUIDED_BY_FATE).unwrap();
    let samut = s
        .find_on_battlefield(P0, &SAMUT_VIZIER_OF_NAKTAMUN)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[calix, samut], P1);
    // First strike: the enchanted Samut deals damage first.
    let s = advance_until(&s, |s| s.priority.is_some() && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    let grounds = s.find_on_battlefield(P0, &TRAINING_GROUNDS).unwrap();
    let s = choose(&s, P0, vec![grounds]);
    let count_grounds = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Training Grounds")
            .count()
    };
    assert_eq!(count_grounds(&s), 2, "the token copy");
    // The copy entering triggers constellation; then Calix deals damage.
    let s = choose_targets(&s, P0, vec![Target::Object(calix)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert!(
        s.stack.is_empty(),
        "already done this turn: Calix's trigger doesn't trigger"
    );
    assert_eq!(count_grounds(&s), 2);
}

/// P0 starts combat and declares `attackers` against P1.
fn declare_attack(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// The copy P0 is offered to cast (`EffectChoice::CastCopy`).
fn pending_copy(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected to cast a copy, got {other:?}"),
    }
}

/// A test artifact with "{0}: Target opponent loses `n` life."
fn life_drain(n: i32) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-drain"), "Drain", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(n),
            },
        )
        .with_text("Target opponent loses life."),
    )
}

/// Narset, Enlightened Exile: "Creatures you control have prowess." and
/// "Whenever Narset attacks, exile target noncreature, nonland card with
/// mana value less than Narset's power from a graveyard and copy it. You may
/// cast the copy without paying its mana cost."
#[test]
fn narset_copies_a_cheap_noncreature_card_from_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[NARSET_ENLIGHTENED_EXILE, GRIZZLY_BEARS])
        .graveyard(
            P1,
            &[
                GRIZZLY_BEARS,
                LIGHTNING_STRIKE,
                SHIVAN_DRAGON,
                SPARK_RUPTURE,
            ],
        )
        .graveyard(P0, &[FOREST])
        .build();
    let narset = s
        .find_on_battlefield(P0, &NARSET_ENLIGHTENED_EXILE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        s.abilities_of(bears).iter().any(|a| matches!(
            a,
            Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.contains("Prowess"))
        )),
        "creatures you control have prowess"
    );
    let s = declare_attack(&s, &[narset]);
    let strike = s.find_in_graveyard(P1, &LIGHTNING_STRIKE).unwrap();
    let dead_bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let dragon = s.find_in_graveyard(P1, &SHIVAN_DRAGON).unwrap();
    let rupture = s.find_in_graveyard(P1, &SPARK_RUPTURE).unwrap();
    // Not a creature card, not a land card, mana value less than Narset's
    // power (3): a creature, a land, mana value 6 and mana value 3.
    for bad in [dead_bears, forest, dragon, rupture] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(strike)]));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_STRIKE).is_none());
    let copy = pending_copy(&s);
    let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    // The copy was cast, so prowess triggers (a noncreature spell).
    let narset = s
        .find_on_battlefield(P0, &NARSET_ENLIGHTENED_EXILE)
        .unwrap();
    // A prowess trigger for each creature, then the copy.
    assert_eq!(s.stack.len(), 3);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(
        s.player(P1).life,
        17,
        "the copy of Lightning Strike resolved"
    );
    assert_eq!(s.power(narset), Some(4), "prowess");
    assert_eq!(s.power(bears), Some(3), "prowess");
}

/// Nashi, Moon's Legacy: "Menace, ward {1}" and "Whenever Nashi attacks,
/// exile up to one target legendary or Rat card from your graveyard and copy
/// it. You may cast the copy. (You still pay its costs.)"
#[test]
fn nashi_copies_a_legendary_card_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[NASHI_MOONS_LEGACY])
        .graveyard(P0, &[TAZRI_STALWART_SURVIVOR, GRIZZLY_BEARS])
        .graveyard(P1, &[SIGARDA_FONT_OF_BLESSINGS])
        .build();
    let nashi = s.find_on_battlefield(P0, &NASHI_MOONS_LEGACY).unwrap();
    assert!(s.has_keyword(nashi, Keyword::Menace));
    let s = declare_attack(&s, &[nashi]);
    let tazri = s.find_in_graveyard(P0, &TAZRI_STALWART_SURVIVOR).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SIGARDA_FONT_OF_BLESSINGS).unwrap();
    // Legendary or Rat, in your graveyard: not Bears, not their legend.
    for bad in [bears, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(tazri)]));
    assert!(s.find_in_graveyard(P0, &TAZRI_STALWART_SURVIVOR).is_none());
    let copy = pending_copy(&s);
    // You still pay its costs: no mana, no cast.
    assert!(cast_from(&s, P0, copy, vec![], Payment::from_pool()).is_err());
    let paid = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .add_to(&s);
    let paid = resolve_top(&cast_from(&paid, P0, copy, vec![], Payment::from_pool()).unwrap());
    let tokens = paid
        .permanents()
        .filter(|o| o.card.name == "Tazri, Stalwart Survivor")
        .collect::<Vec<_>>();
    assert_eq!(
        tokens.len(),
        1,
        "a copy of a permanent spell becomes a token"
    );
    assert!(tokens[0].card.is_token);
}

/// Ob Nixilis, Captive Kingpin: "Whenever one or more opponents each lose
/// exactly 1 life, put a +1/+1 counter on Ob Nixilis. Exile the top card of
/// your library. Until your next end step, you may play that card."
#[test]
fn ob_nixilis_triggers_on_exactly_one_life_lost() {
    let build = |n: i32| {
        Scenario::new()
            .battlefield(P0, &[OB_NIXILIS_CAPTIVE_KINGPIN])
            .permanent(P0, life_drain(n))
            .library(P0, &[FOREST, ISLAND])
            .build()
    };
    let drain = |s: &GameState| {
        let drain = s.find_on_battlefield_named(P0, "Drain").unwrap();
        activate(
            s,
            P0,
            drain,
            0,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap()
    };
    // Exactly 1: the trigger, then the ability.
    let s = resolve_top(&resolve_top(&drain(&build(1))));
    let ob = s
        .find_on_battlefield(P0, &OB_NIXILIS_CAPTIVE_KINGPIN)
        .unwrap();
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(
        s.object(ob).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Losing 2 life doesn't trigger it.
    let s = resolve_top(&drain(&build(2)));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.stack.is_empty());
    assert_eq!(
        s.object(
            s.find_on_battlefield(P0, &OB_NIXILIS_CAPTIVE_KINGPIN)
                .unwrap()
        )
        .unwrap()
        .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Ob Nixilis, Captive Kingpin (ruling): the combat damage dealt to an
/// opponent at once is one loss of life: two 1/1s make them lose 2, which
/// doesn't trigger it; one 1/1 makes them lose exactly 1, which does.
#[test]
fn ob_nixilis_counts_combat_damage_as_one_loss() {
    for (attackers, triggers) in [(2, false), (1, true)] {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[OB_NIXILIS_CAPTIVE_KINGPIN, LLANOWAR_ELVES, LLANOWAR_ELVES],
            )
            .library(P0, &[FOREST, ISLAND])
            .build();
        let elves: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.name == "Llanowar Elves")
            .map(|o| o.id)
            .take(attackers)
            .collect();
        let s = declare_attack(&s, &elves);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        });
        assert_eq!(s.player(P1).life, 20 - attackers as i32);
        assert_eq!(!s.stack.is_empty(), triggers, "{attackers} attacking");
    }
}

/// Rebuild the City: "Choose target land. Create three tokens that are
/// copies of it, except they're 3/3 creatures in addition to their other
/// types and they have vigilance and menace."
#[test]
fn rebuild_the_city_makes_three_land_creature_copies() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[REBUILD_THE_CITY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REBUILD_THE_CITY,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let tokens: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 3);
    for t in tokens {
        assert_eq!(s.object(t).unwrap().controller, P0);
        assert!(s.is_creature(t));
        assert!(s.characteristics(t).unwrap().has_type(CardType::Land));
        assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(3)));
        assert!(s.has_keyword(t, Keyword::Vigilance));
        assert!(s.has_keyword(t, Keyword::Menace));
    }
}

/// Sarkhan, Soul Aflame: "Dragon spells you cast cost {1} less to cast." and
/// "Whenever a Dragon you control enters, you may have Sarkhan become a copy
/// of it until end of turn, except its name is Sarkhan, Soul Aflame and it's
/// legendary in addition to its other types."
#[test]
fn sarkhan_soul_aflame_cheapens_dragons_and_copies_them() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_SOUL_AFLAME])
        .hand(P0, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sarkhan = s.find_on_battlefield(P0, &SARKHAN_SOUL_AFLAME).unwrap();
    // {4}{R}{R} costs {3}{R}{R} with five mana.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SHIVAN_DRAGON,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    assert_eq!(s.object(sarkhan).unwrap().card.name, "Sarkhan, Soul Aflame");
    assert_eq!((s.power(sarkhan), s.toughness(sarkhan)), (Some(5), Some(5)));
    assert!(s.has_keyword(sarkhan, Keyword::Flying));
    assert!(
        s.characteristics(sarkhan)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    assert!(s.characteristics(sarkhan).unwrap().has_subtype("Dragon"));
}

/// Sarkhan, Soul Aflame: declining leaves him as he is, and only your
/// Dragons trigger it.
#[test]
fn sarkhan_soul_aflame_may_decline_the_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_SOUL_AFLAME])
        .hand(P0, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let sarkhan = s.find_on_battlefield(P0, &SARKHAN_SOUL_AFLAME).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SHIVAN_DRAGON,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 0);
    assert_eq!((s.power(sarkhan), s.toughness(sarkhan)), (Some(2), Some(4)));
}

/// Nahiri's Resolve: "Creatures you control get +1/+0 and have haste." and
/// "At the beginning of your end step, exile any number of nontoken
/// artifacts and/or creatures you control. Return those cards to the
/// battlefield under their owner's control at the beginning of your next
/// upkeep."
#[test]
fn nahiris_resolve_blinks_your_permanents_until_next_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRIS_RESOLVE, GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bears), Some(3), "+1/+0");
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert_eq!(s.power(cub), Some(2), "only your creatures");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.priority.is_some() && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "exiled"
    );
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some(), "not chosen");
    // Back at the beginning of your next upkeep.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Nahiri, Forged in Fury: "Affinity for Equipment" and "Whenever an
/// equipped creature you control attacks, exile the top card of your
/// library. You may play that card this turn. You may cast Equipment spells
/// this way without paying their mana costs."
#[test]
fn nahiri_forged_in_fury_plays_exiled_cards_and_casts_equipment_free() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[NAHIRI_FORGED_IN_FURY, GRIZZLY_BEARS])
            .attached(P0, &BASILISK_COLLAR, P0, &GRIZZLY_BEARS)
            .library(P0, &[top, FOREST])
            .build()
    };
    let attack_with_bears = |s: &GameState| {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = declare_attack(s, &[bears]);
        resolve_top(&s)
    };
    // An Equipment card: cast for free.
    let s = attack_with_bears(&build(LOXODON_WARHAMMER));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let warhammer = exiled(&s, &LOXODON_WARHAMMER);
    // Or paying its mana cost, by the first permission.
    let paid = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    assert!(cast_from(&paid, P0, warhammer, vec![], Payment::from_pool()).is_ok());
    let s = resolve_top(&cast_from(&s, P0, warhammer, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &LOXODON_WARHAMMER).is_some());
    // A different card: playable, but not free.
    let s = attack_with_bears(&build(SHOCK));
    let shock = exiled(&s, &SHOCK);
    assert!(
        cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).is_err(),
        "only Equipment spells are free"
    );
    let paid = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    assert!(
        cast_from(
            &paid,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // Affinity for Equipment: {4}{R}{W} costs {3}{R}{W} with a Basilisk Collar.
    let s = Scenario::new()
        .battlefield(P0, &[BASILISK_COLLAR])
        .hand(P0, &[NAHIRI_FORGED_IN_FURY])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(try_cast(&s, P0, &NAHIRI_FORGED_IN_FURY, vec![], Payment::from_pool()).is_ok());
}

/// Kiora, Sovereign of the Deep: "Vigilance, ward {3}" and "Whenever you cast
/// a Kraken, Leviathan, Octopus, or Serpent spell from your hand, look at the
/// top X cards of your library, where X is that spell's mana value. You may
/// cast a spell with mana value less than X from among them without paying
/// its mana cost. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn kiora_casts_a_cheaper_spell_from_the_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_SOVEREIGN_OF_THE_DEEP])
        .hand(P0, &[GIANT_OCTOPUS])
        .library(
            P0,
            &[FOREST, GRIZZLY_BEARS, SHIVAN_DRAGON, SHOCK, ISLAND, ISLAND],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P0, &GIANT_OCTOPUS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger is above the Octopus");
    let s = resolve_top(&s);
    // The top four are Forest, Bears, Dragon, Shock: Bears and Shock have a
    // mana value less than 4; the Forest is a land and the Dragon costs 6.
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    assert_eq!(castable_now(&s), [bears, shock]);
    // Not casting it: all four go to the bottom.
    let declined = option(&s, P0, 0);
    let top = declined.object(declined.player(P0).library[0]).unwrap();
    assert_eq!(top.card.oracle_id.as_ref(), Some(&ISLAND));
    assert_eq!(declined.player(P0).library.len(), 6);
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The other three of the top four went to the bottom; the rest of the
    // library (two Islands) is on top.
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.oracle_id.as_ref(), Some(&ISLAND));
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Kiora, Sovereign of the Deep: only a Kraken, Leviathan, Octopus or
/// Serpent spell from your hand.
#[test]
fn kiora_ignores_other_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_SOVEREIGN_OF_THE_DEEP])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Karn, Legacy Reforged: "Karn's power and toughness are each equal to the
/// greatest mana value among artifacts you control." and "At the beginning
/// of your upkeep, add {C} for each artifact you control. This mana can't be
/// spent to cast nonartifact spells. Until end of turn, you don't lose this
/// mana as steps and phases end."
#[test]
fn karn_legacy_reforged_adds_mana_for_artifacts_and_artifact_spells_only() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[KARN_LEGACY_REFORGED, SOL_RING, MIND_STONE])
        .hand(P0, &[GRIZZLY_BEARS, MIND_STONE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_LEGACY_REFORGED).unwrap();
    // Karn is an artifact of mana value 5.
    assert_eq!((s.power(karn), s.toughness(karn)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.priority.is_some() && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Colorless),
        3,
        "Karn, Sol Ring and Mind Stone"
    );
    // It stays through steps and phases this turn.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
    // Not a nonartifact spell...
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "can't cast a nonartifact spell with it"
    );
    // ...but an artifact spell is fine.
    let s = resolve_top(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    assert_eq!(s.find_all_on_battlefield(P0, &MIND_STONE).len(), 2);
    // Rule 106.6: "can't be spent to cast nonartifact spells" leaves
    // activated abilities allowed: the last {C} pays Mind Stone's {1}.
    let stone = s.find_all_on_battlefield(P0, &MIND_STONE)[0];
    let s = activate(&s, P0, stone, 1, vec![], Payment::from_pool())
        .expect("Karn's mana pays an activated ability");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Ruling (Calix): only creating a token uses up "do this only once each
/// turn" (603.2h). Saying yes with no nonlegendary enchantment to copy
/// creates nothing, so Calix's own damage later in the turn triggers it
/// again.
#[test]
fn calix_saying_yes_with_nothing_to_copy_doesnt_use_up_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CALIX_GUIDED_BY_FATE, SAMUT_VIZIER_OF_NAKTAMUN])
        .attached(P1, &CRYSTAL_CARAPACE, P0, &SAMUT_VIZIER_OF_NAKTAMUN)
        .build();
    let calix = s.find_on_battlefield(P0, &CALIX_GUIDED_BY_FATE).unwrap();
    let samut = s
        .find_on_battlefield(P0, &SAMUT_VIZIER_OF_NAKTAMUN)
        .unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[calix, samut], P1);
    // First strike: the enchanted Samut deals damage first.
    let s = advance_until(&s, |s| s.priority.is_some() && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.pending.is_none(), "nothing to choose: {:?}", s.pending);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "Calix's damage triggers it again");
}

/// Tyvar the Bellicose: rule 603.2c: "they" are the Elves that attacked, one
/// that's no longer attacking among them.
#[test]
fn tyvar_gives_deathtouch_to_the_elves_that_attacked() {
    let s = Scenario::new()
        .battlefield(P0, &[TYVAR_THE_BELLICOSE, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .battlefield(P0, &[RECONNAISSANCE])
        .unknown_library(P1, 3)
        .build();
    let find = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let (tyvar, elves) = (find(&TYVAR_THE_BELLICOSE), find(&LLANOWAR_ELVES));
    let (bears, back) = (find(&GRIZZLY_BEARS), find(&RECONNAISSANCE));
    let s = attack(&to_declare_attackers(&s), P0, &[elves, bears], P1);
    let home = vec![Target::Object(elves)];
    let s = resolve_top(&activate(&s, P0, back, 0, home, Payment::default()).unwrap());
    let s = resolve_top(&s);
    assert!(s.has_keyword(elves, Keyword::Deathtouch));
    assert!(!s.has_keyword(bears, Keyword::Deathtouch));
    assert!(!s.has_keyword(tyvar, Keyword::Deathtouch));
}
