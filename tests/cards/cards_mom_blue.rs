//! Behaviour tests for the blue March of the Machine (MOM) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::mana::Color;
use mtg_engine::*;

/// Eyes of Gitaxias: "Incubate 3. Draw a card."
#[test]
fn eyes_of_gitaxias_incubates_three_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[EYES_OF_GITAXIAS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYES_OF_GITAXIAS,
        vec![],
        Payment::from_pool(),
    ));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(
        s.object(incubator)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Corruption of Towashi: "When this enchantment enters, incubate 4." and
/// "Whenever a permanent you control transforms ..., you may draw a card.
/// Do this only once each turn."
#[test]
fn corruption_of_towashi_draws_once_each_turn_when_a_permanent_transforms() {
    let s = Scenario::new()
        .hand(P0, &[CORRUPTION_OF_TOWASHI, EYES_OF_GITAXIAS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CORRUPTION_OF_TOWASHI,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(
        s.object(incubator)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    let s = resolve_top(&activate(&s, P0, incubator, 0, vec![], Payment::from_pool()).unwrap());
    // The trigger: "you may draw a card".
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 2);
    // Done once this turn: another Incubator transforming doesn't trigger
    // it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYES_OF_GITAXIAS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    let second = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    let s = resolve_top(&activate(&s, P0, second, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Corruption of Towashi: "... or a permanent you control enters
/// transformed, you may draw a card." (rule 712.11a).
#[test]
fn corruption_of_towashi_draws_when_a_permanent_enters_transformed() {
    let id = OracleId::new("test-turner");
    let dfc = CardDefinition::artifact(id.clone(), "Turner", "{1}")
        .with_back_face(CardDefinition::artifact(id, "Turned", "{1}"));
    let returner = CardDefinition::sorcery(OracleId::new("test-return"), "Return", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield_transformed(
            Objects::Matching(ObjectFilter::card_in_graveyard().named("Turner")),
            PlayerRef::Controller,
            None,
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[CORRUPTION_OF_TOWASHI])
        .library(P0, &[ISLAND])
        .card_in_hand(P0, returner)
        .build();
    let s = Scenario::new().card_in_graveyard(P0, dfc).add_to(&s);
    let card = s.find_in_hand_named(P0, "Return").unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::default())
            .build(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Turned").is_some());
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Disturbing Conversion: "When this Aura enters, each player mills two
/// cards." and "Enchanted creature gets -X/-0, where X is the number of cards
/// in its controller's graveyard."
#[test]
fn disturbing_conversion_counts_the_enchanted_creatures_controllers_graveyard() {
    let s = Scenario::new()
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .graveyard(P1, &[ISLAND])
        .graveyard(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .hand(P0, &[DISTURBING_CONVERSION])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let dreadmaw = s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISTURBING_CONVERSION,
        vec![Target::Object(dreadmaw)],
        Payment::from_pool(),
    ));
    // Three cards in its controller's graveyard (not the Aura's controller's).
    let s = resolve_top(&s);
    // Each player milled two: three in P1's graveyard.
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.characteristics(dreadmaw).unwrap().power, Some(3));
}

/// Zephyr Singer: "When this creature enters, put a flying counter on each
/// creature that convoked it."
#[test]
fn zephyr_singer_puts_flying_counters_on_the_creatures_that_convoked_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[ZEPHYR_SINGER])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ZEPHYR_SINGER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears])],
            ..Payment::from_pool()
        },
    )));
    let flying = CounterKind::Named("flying".into());
    assert_eq!(s.object(bears).unwrap().counter(&flying), 1);
    assert_eq!(s.object(elves).unwrap().counter(&flying), 0);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Oculus Whelp: "As long as you control a transformed permanent, this
/// creature has 'When this creature dies, draw a card.'"
#[test]
fn oculus_whelp_draws_on_death_while_you_control_a_transformed_permanent() {
    let dies = |transform: bool| {
        let destroy = CardDefinition::instant(OracleId::new("test-destroy"), "Destroy", "{0}")
            .spell(
                vec![TargetSpec::object(ObjectFilter::creature())],
                Effect::Destroy(Objects::Target(0)),
            );
        let s = Scenario::new()
            .battlefield(P0, &[OCULUS_WHELP])
            .library(P0, &[ISLAND, ISLAND])
            .hand(P0, &[EYES_OF_GITAXIAS])
            .card_in_hand(P0, destroy)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &EYES_OF_GITAXIAS,
            vec![],
            Payment::from_pool(),
        ));
        let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
        let s = if transform {
            resolve_top(&activate(&s, P0, incubator, 0, vec![], Payment::from_pool()).unwrap())
        } else {
            s
        };
        let whelp = s.find_on_battlefield(P0, &OCULUS_WHELP).unwrap();
        let card = s.find_in_hand_named(P0, "Destroy").unwrap();
        let hand = s.player(P0).hand.len() - 1;
        let mut s = act(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(whelp)])
                .payment(Payment::from_pool())
                .build(),
        );
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s.player(P0).hand.len() - hand
    };
    assert_eq!(dies(true), 1);
    assert_eq!(dies(false), 0);
}

/// Invasion of Arcavios: "When this Siege enters, search your library,
/// graveyard, and/or outside the game for an instant or sorcery card you
/// own, reveal it, and put it into your hand. If you search your library
/// this way, shuffle." Leaving the library out, a card from outside the
/// game.
#[test]
fn invasion_of_arcavios_finds_an_instant_outside_the_game() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_ARCAVIOS_INVOCATION_OF_THE_FOUNDERS])
        .library(P0, &[OPT])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .sideboard(P0, &[NEGATE, BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_ARCAVIOS_INVOCATION_OF_THE_FOUNDERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1); // not the library
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::SearchWithOutsideGame {
                library,
                outside,
                graveyard,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("expected the search: {:?}", s.pending)
    };
    assert!(library.is_empty());
    assert_eq!(outside, &vec![0], "Negate, not the Bear Cub");
    assert_eq!(graveyard.len(), 1);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &NEGATE).is_some());
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// Invocation of the Founders: "Whenever you cast an instant or sorcery
/// spell from your hand, you may copy that spell. You may choose new
/// targets for the copy."
#[test]
fn invocation_of_the_founders_copies_a_spell_cast_from_hand() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_ARCAVIOS_INVOCATION_OF_THE_FOUNDERS])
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
    assert_eq!(s.stack.len(), 2, "the Bolt and the trigger");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1); // copy it
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 14);
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn convoking(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Convoke(ids)],
        ..Payment::from_pool()
    }
}

/// The opponent (P1, active) casts `card` and passes priority, so P0 may
/// respond to it: the spell is the top of the stack.
fn opponent_casts(
    card: &OracleId,
    targets: Vec<Target>,
    mana: &[(ManaType, u32)],
    configure: impl Fn(Scenario) -> Scenario,
) -> GameState {
    let mut sc = Scenario::new()
        .active_player(P1)
        .hand(P1, std::slice::from_ref(card));
    for (m, n) in mana {
        sc = sc.mana(P1, *m, *n);
    }
    let s = configure(sc).build();
    let s = cast(&s, P1, card, targets, Payment::from_pool());
    act(&s, GameAction::pass(P1))
}

/// Artistic Refusal, counter mode.
#[test]
fn artistic_refusal_counters_a_spell() {
    let s = opponent_casts(&GRIZZLY_BEARS, vec![], &[(ManaType::Green, 2)], |sc| {
        sc.hand(P0, &[ARTISTIC_REFUSAL])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 4)
    });
    let bears = spell_at(&s, 0);
    let refusal = s.find_in_hand(P0, &ARTISTIC_REFUSAL).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, refusal)
            .targets(vec![Target::Object(bears)])
            .payment(Payment::from_pool())
            .modes(vec![0])
            .build(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Artistic Refusal, both modes: counter, then draw two and discard one.
#[test]
fn artistic_refusal_counters_and_loots_with_both_modes() {
    let s = opponent_casts(&GRIZZLY_BEARS, vec![], &[(ManaType::Green, 2)], |sc| {
        sc.hand(P0, &[ARTISTIC_REFUSAL])
            .library(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 4)
    });
    let bears = spell_at(&s, 0);
    let refusal = s.find_in_hand(P0, &ARTISTIC_REFUSAL).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, refusal)
            .targets(vec![Target::Object(bears)])
            .payment(Payment::from_pool())
            .modes(vec![0, 1])
            .build(),
    );
    let s = resolve_top(&s);
    // Discard one of the two cards drawn.
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    // Artistic Refusal and the discarded card.
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Artistic Refusal: convoke pays for the spell with creatures.
#[test]
fn artistic_refusal_convokes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[ARTISTIC_REFUSAL])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let creatures: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let refusal = s.find_in_hand(P0, &ARTISTIC_REFUSAL).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, refusal)
            .payment(convoking(creatures.clone()))
            .modes(vec![1])
            .build(),
    );
    assert!(creatures.iter().all(|c| s.object(*c).unwrap().tapped));
}

/// Assimilate Essence: they pay {4}, so it isn't countered and you incubate 2.
#[test]
fn assimilate_essence_incubates_when_they_pay() {
    let s = opponent_casts(
        &GRIZZLY_BEARS,
        vec![],
        &[(ManaType::Green, 2), (ManaType::Colorless, 4)],
        |sc| {
            sc.hand(P0, &[ASSIMILATE_ESSENCE])
                .mana(P0, ManaType::Blue, 2)
        },
    );
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSIMILATE_ESSENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
    // Their spell is still on the stack.
    assert!(s.stack.iter().any(|e| e.source_object() == bears));
}

/// Assimilate Essence: they don't pay, so it's countered and nothing is
/// incubated.
#[test]
fn assimilate_essence_counters_when_they_dont_pay() {
    let s = opponent_casts(&GRIZZLY_BEARS, vec![], &[(ManaType::Green, 2)], |sc| {
        sc.hand(P0, &[ASSIMILATE_ESSENCE])
            .mana(P0, ManaType::Blue, 2)
    });
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSIMILATE_ESSENCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = pay(&s, P1, None);
    assert!(s.find_on_battlefield_named(P0, "Incubator Token").is_none());
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Assimilate Essence: only a creature or battle spell is a legal target.
#[test]
fn assimilate_essence_targets_only_creature_or_battle_spells() {
    let s = opponent_casts(
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        &[(ManaType::Red, 1)],
        |sc| {
            sc.hand(P0, &[ASSIMILATE_ESSENCE])
                .mana(P0, ManaType::Blue, 2)
        },
    );
    let bolt = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &ASSIMILATE_ESSENCE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Astral Wingspan: draws a card when it enters; the enchanted creature gets
/// +2/+2 and flying.
#[test]
fn astral_wingspan_draws_and_enchants() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ASTRAL_WINGSPAN])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASTRAL_WINGSPAN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Captive Weird: transforming ({3}{R/P}) into Compleated Conjurer exiles
/// the top card of your library and lets you play it until the end of your
/// next turn.
#[test]
fn captive_weird_transforms_and_exiles_the_top_card_to_play() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTIVE_WEIRD_COMPLEATED_CONJURER])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let weird = s
        .find_on_battlefield(P0, &CAPTIVE_WEIRD_COMPLEATED_CONJURER)
        .unwrap();
    assert!(s.has_keyword(weird, Keyword::Defender));
    let index = ability_index(&s, weird, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, weird, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, weird), "Compleated Conjurer");
    // The trigger.
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    // It may be played from exile (a land: play it).
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Change the Equation: counter a spell with mana value 2 or less.
#[test]
fn change_the_equation_counters_a_cheap_spell() {
    let s = opponent_casts(&GRIZZLY_BEARS, vec![], &[(ManaType::Green, 2)], |sc| {
        sc.hand(P0, &[CHANGE_THE_EQUATION])
            .mana(P0, ManaType::Blue, 2)
    });
    let bears = spell_at(&s, 0);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &CHANGE_THE_EQUATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Change the Equation: the first mode refuses a spell with mana value 3.
#[test]
fn change_the_equation_first_mode_refuses_a_spell_with_mana_value_three() {
    let s = opponent_casts(
        &SERRA_ANGEL,
        vec![],
        &[(ManaType::White, 2), (ManaType::Colorless, 3)],
        |sc| {
            sc.hand(P0, &[CHANGE_THE_EQUATION])
                .mana(P0, ManaType::Blue, 2)
        },
    );
    let angel = spell_at(&s, 0);
    let attempt = |mode| {
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &CHANGE_THE_EQUATION).unwrap())
                .targets(vec![Target::Object(angel)])
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attempt(0).is_err());
    // Serra Angel is white: the second mode wants a red or green spell.
    assert!(attempt(1).is_err());
}

/// Change the Equation: counter a red or green spell with mana value 6 or
/// less.
#[test]
fn change_the_equation_counters_a_green_spell() {
    let s = opponent_casts(&COLOSSAL_DREADMAW, vec![], &[(ManaType::Green, 6)], |sc| {
        sc.hand(P0, &[CHANGE_THE_EQUATION])
            .mana(P0, ManaType::Blue, 2)
    });
    let dreadmaw = spell_at(&s, 0);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &CHANGE_THE_EQUATION,
        vec![Target::Object(dreadmaw)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).is_none());
}

/// Chrome Host Seedshark: incubate X for a noncreature spell, X its mana
/// value.
#[test]
fn chrome_host_seedshark_incubates_by_the_spells_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROME_HOST_SEEDSHARK])
        .hand(P0, &[EYES_OF_GITAXIAS, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A creature spell does nothing.
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield_named(P0, "Incubator Token").is_none());
    // Eyes of Gitaxias (mana value 3): the Seedshark's incubate 3 first, then
    // the spell's own incubate 3.
    let s = cast(&s, P0, &EYES_OF_GITAXIAS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 3);
    let s = resolve_top(&s);
    let incubators: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Incubator Token")
        .collect();
    assert_eq!(incubators.len(), 2);
}

/// Complete the Circuit: sorceries can be cast at instant speed this turn,
/// and the next instant or sorcery you cast is copied twice.
#[test]
fn complete_the_circuit_gives_flash_to_sorceries_and_copies_the_next_spell() {
    // The opponent's turn: P0 responds to a creature spell.
    let s = opponent_casts(&GRIZZLY_BEARS, vec![], &[(ManaType::Green, 2)], |sc| {
        sc.hand(P0, &[COMPLETE_THE_CIRCUIT, EYES_OF_GITAXIAS])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 7)
    });
    // Without the Circuit a sorcery can't be cast now.
    assert!(try_cast(&s, P0, &EYES_OF_GITAXIAS, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMPLETE_THE_CIRCUIT,
        vec![],
        Payment::from_pool(),
    ));
    // The Circuit resolved; the opponent's spell is still there, and P0
    // gets priority again once the opponent passes.
    assert_eq!(s.stack.len(), 1);
    let s = act(&s, GameAction::pass(s.priority.unwrap()));
    // Now the sorcery is castable, and it's copied twice.
    let s = cast(&s, P0, &EYES_OF_GITAXIAS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(
        s.stack.len(),
        4,
        "their spell, Eyes of Gitaxias and two copies"
    );
}

/// Ephara's Dispersal: costs {2} less when it targets an attacking creature;
/// returns the creature and surveils 2.
#[test]
fn epharas_dispersal_is_cheaper_for_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[EPHARAS_DISPERSAL])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Not attacking: {2}{U} can't be paid with a single {U}.
    assert!(
        try_cast(
            &s,
            P0,
            &EPHARAS_DISPERSAL,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn epharas_dispersal_costs_two_less_for_an_attacker_and_surveils() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[EPHARAS_DISPERSAL])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    // P0 has priority in the declare attackers step after P1 passes.
    let s = if s.priority == Some(P0) {
        s
    } else {
        act(&s, GameAction::pass(s.priority.unwrap()))
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &EPHARAS_DISPERSAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // Surveil 2: keep both cards on top.
    let s = keep_all(&s);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Expedition Lookout: a defender, until an opponent has eight or more cards
/// in their graveyard, when it can attack and can't be blocked.
#[test]
fn expedition_lookout_attacks_unblockably_with_eight_cards_in_their_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPEDITION_LOOKOUT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST; 8])
        .build();
    let lookout = s.find_on_battlefield(P0, &EXPEDITION_LOOKOUT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[lookout], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: lookout
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn expedition_lookout_stays_a_defender_with_seven_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[EXPEDITION_LOOKOUT])
        .graveyard(P1, &[FOREST; 7])
        .build();
    let lookout = s.find_on_battlefield(P0, &EXPEDITION_LOOKOUT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: lookout,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Faerie Mastermind: "Flash", flying; draws when an opponent draws their
/// second card each turn (not their first).
#[test]
fn faerie_mastermind_draws_when_an_opponent_draws_their_second_card() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[FAERIE_MASTERMIND])
        .battlefield(P1, &[FURTIVE_ANALYST])
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let mastermind = s.find_on_battlefield(P0, &FAERIE_MASTERMIND).unwrap();
    assert!(s.has_keyword(mastermind, Keyword::Flash));
    assert!(s.has_keyword(mastermind, Keyword::Flying));
    let analyst = s.find_on_battlefield(P1, &FURTIVE_ANALYST).unwrap();
    // Their draw step: the first card, no trigger.
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.priority == Some(P1)
    });
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 0);
    // The second card.
    s.player_mut(P1).mana_pool.add(ManaType::Colorless, 2);
    let index = ability_index(&s, analyst, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P1, analyst, index, vec![], Payment::from_pool()).unwrap());
    let card = s.player(P1).hand[0];
    let s = choose(&s, P1, vec![card]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Faerie Mastermind: "{3}{U}: Each player draws a card."
#[test]
fn faerie_mastermind_makes_each_player_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[FAERIE_MASTERMIND])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mastermind = s.find_on_battlefield(P0, &FAERIE_MASTERMIND).unwrap();
    let index = ability_index(&s, mastermind, "Each player draws a card");
    let s =
        resolve_top(&activate(&s, P0, mastermind, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Furtive Analyst: "{2}, {T}: Draw a card, then discard a card."
#[test]
fn furtive_analyst_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[FURTIVE_ANALYST])
        .library(P0, &[FOREST])
        .hand(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let analyst = s.find_on_battlefield(P0, &FURTIVE_ANALYST).unwrap();
    let index = ability_index(&s, analyst, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, analyst, index, vec![], Payment::from_pool()).unwrap());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.object(analyst).unwrap().tapped);
}

/// Halo-Charged Skaab: each player mills two; you may put an instant, sorcery
/// or battle card from your graveyard on top of your library.
#[test]
fn halo_charged_skaab_mills_and_puts_a_spell_on_top() {
    let s = Scenario::new()
        .hand(P0, &[HALO_CHARGED_SKAAB])
        .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HALO_CHARGED_SKAAB,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    // Only the Lightning Bolt qualifies (a creature card doesn't).
    let bolt = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .unwrap();
    let bears = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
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
    let s = choose(&s, P0, vec![bolt]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Lightning Bolt");
}

/// Invasion of Kamigawa: taps target artifact or creature an opponent
/// controls and puts a stun counter on it.
#[test]
fn invasion_of_kamigawa_taps_and_stuns() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[INVASION_OF_KAMIGAWA_ROOFTOP_SABOTEURS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_KAMIGAWA_ROOFTOP_SABOTEURS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        1
    );
}

/// Rooftop Saboteurs: a 2/3 flier that draws when it deals combat damage to a
/// player.
#[test]
fn rooftop_saboteurs_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_KAMIGAWA_ROOFTOP_SABOTEURS])
        .library(P0, &[FOREST])
        .build();
    let saboteurs = s
        .find_on_battlefield(P0, &INVASION_OF_KAMIGAWA_ROOFTOP_SABOTEURS)
        .unwrap();
    assert!(s.has_keyword(saboteurs, Keyword::Flying));
    let s = hit_unblocked(&s, saboteurs);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 18);
}

/// Invasion of Segovia: two 1/1 blue Kraken tokens with trample.
#[test]
fn invasion_of_segovia_creates_two_krakens() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_SEGOVIA_CAETUS_SEA_TYRANT_OF_SEGOVIA])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_SEGOVIA_CAETUS_SEA_TYRANT_OF_SEGOVIA,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let krakens: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Kraken Token")
        .collect();
    assert_eq!(krakens.len(), 2);
    assert!(krakens.iter().all(|k| s.has_keyword(*k, Keyword::Trample)));
}

/// Caetus: noncreature spells you cast have convoke (a creature spell
/// doesn't).
#[test]
fn caetus_gives_noncreature_spells_convoke() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_SEGOVIA_CAETUS_SEA_TYRANT_OF_SEGOVIA])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, GRIZZLY_BEARS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Giant Growth ({G}) paid by tapping a green creature.
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let paid = act(
        &s,
        GameAction::cast(P0, growth)
            .targets(vec![Target::Object(bears)])
            .payment(convoking(vec![cub]))
            .build(),
    );
    assert!(paid.object(cub).unwrap().tapped);
    // A creature spell can't be convoked.
    let spell = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let refused = apply(
        &s,
        GameAction::cast(P0, spell)
            .payment(convoking(vec![cub, bears]))
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

/// Caetus: "At the beginning of your end step, untap up to four target
/// creatures."
#[test]
fn caetus_untaps_creatures_at_your_end_step() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_SEGOVIA_CAETUS_SEA_TYRANT_OF_SEGOVIA])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(cub)],
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(!s.object(cub).unwrap().tapped);
}

/// Invasion of Vryn: draw three cards, then discard a card.
#[test]
fn invasion_of_vryn_loots_three() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_VRYN_OVERLOADED_MAGE_RING])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_VRYN_OVERLOADED_MAGE_RING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Overloaded Mage-Ring: "{1}, {T}, Sacrifice this artifact: Copy target
/// spell you control."
#[test]
fn overloaded_mage_ring_copies_a_spell_you_control() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_VRYN_OVERLOADED_MAGE_RING])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s
        .find_on_battlefield(P0, &INVASION_OF_VRYN_OVERLOADED_MAGE_RING)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let index = ability_index(&s, ring, "Copy target spell");
    let s = activate(
        &s,
        P0,
        ring,
        index,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    // The copy is on the stack above the Bolt.
    assert_eq!(s.stack.len(), 2);
    assert!(
        s.find_on_battlefield(P0, &INVASION_OF_VRYN_OVERLOADED_MAGE_RING)
            .is_none()
    );
}

/// Jin-Gitaxias: "Whenever you cast a noncreature spell with mana value 3 or
/// greater, draw a card."
#[test]
fn jin_gitaxias_draws_for_expensive_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[JIN_GITAXIAS_THE_GREAT_SYNTHESIS])
        .hand(P0, &[EYES_OF_GITAXIAS, LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    // Mana value 1: nothing.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // Mana value 3: draws.
    let s = cast(&s, P0, &EYES_OF_GITAXIAS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Jin-Gitaxias: transforms only with seven or more cards in hand.
#[test]
fn jin_gitaxias_transforms_only_with_seven_cards_in_hand() {
    let build = |cards: usize| {
        Scenario::new()
            .battlefield(P0, &[JIN_GITAXIAS_THE_GREAT_SYNTHESIS])
            .unknown_hand(P0, cards)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build(6);
    let jin = s
        .find_on_battlefield(P0, &JIN_GITAXIAS_THE_GREAT_SYNTHESIS)
        .unwrap();
    let index = ability_index(&s, jin, "Exile Jin-Gitaxias");
    assert!(activate(&s, P0, jin, index, vec![], Payment::from_pool()).is_err());
    let s = build(7);
    let jin = s
        .find_on_battlefield(P0, &JIN_GITAXIAS_THE_GREAT_SYNTHESIS)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, jin, index, vec![], Payment::from_pool()).unwrap());
    let saga = s
        .find_on_battlefield(P0, &JIN_GITAXIAS_THE_GREAT_SYNTHESIS)
        .unwrap();
    assert_eq!(face_name(&s, saga), "The Great Synthesis");
}

/// The Great Synthesis I (as it enters): draw cards equal to the number of
/// cards in your hand; no maximum hand size for as long as you control it.
#[test]
fn the_great_synthesis_chapter_one_draws_for_each_card_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[JIN_GITAXIAS_THE_GREAT_SYNTHESIS])
        .unknown_hand(P0, 7)
        .unknown_library(P0, 20)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let jin = s
        .find_on_battlefield(P0, &JIN_GITAXIAS_THE_GREAT_SYNTHESIS)
        .unwrap();
    let index = ability_index(&s, jin, "Exile Jin-Gitaxias");
    let s = resolve_top(&activate(&s, P0, jin, index, vec![], Payment::from_pool()).unwrap());
    // Chapter I triggered as it entered.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 14);
    // Through the cleanup step: no discard to seven.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.player(P0).hand.len(), 14);
}

/// The Great Synthesis II: return all non-Phyrexian creatures to their
/// owners' hands.
#[test]
fn the_great_synthesis_chapter_two_returns_non_phyrexians() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[JIN_GITAXIAS_THE_GREAT_SYNTHESIS])
        .battlefield(P0, &[GRIZZLY_BEARS, ALABASTER_HOST_SANCTIFIER])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(
        s.find_on_battlefield(P0, &ALABASTER_HOST_SANCTIFIER)
            .is_some()
    );
}

/// The Great Synthesis III: cast any number of spells from your hand free,
/// then exile it and return it front face up.
#[test]
fn the_great_synthesis_chapter_three_casts_free_and_returns_jin_gitaxias() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield_transformed(P0, &[JIN_GITAXIAS_THE_GREAT_SYNTHESIS])
        .counters(
            P0,
            &JIN_GITAXIAS_THE_GREAT_SYNTHESIS,
            CounterKind::lore(),
            1,
        )
        .hand(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    // The free casts are offered as the chapter resolves.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { free: true, .. },
            ..
        })
    ));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    // Stop casting: the Saga is exiled and returns front face up.
    let s = option(&s, P0, 0);
    let jin = s
        .find_on_battlefield(P0, &JIN_GITAXIAS_THE_GREAT_SYNTHESIS)
        .unwrap();
    assert_eq!(face_name(&s, jin), "Jin-Gitaxias");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Meeting of Minds: draws two cards, convoked.
#[test]
fn meeting_of_minds_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[MEETING_OF_MINDS])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tapped: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast(&s, P0, &MEETING_OF_MINDS, vec![], convoking(tapped)));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Moment of Truth: one of the top three into your hand, one into your
/// graveyard, one on the bottom.
#[test]
fn moment_of_truth_sorts_the_top_three() {
    let s = Scenario::new()
        .hand(P0, &[MOMENT_OF_TRUTH])
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_TRUTH,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let graveyard: Vec<String> = s
        .player(P0)
        .graveyard
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert!(graveyard.contains(&"Island".to_string()));
    // The remaining Plains is on the bottom, under the untouched Swamp.
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 2);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Swamp");
    assert_eq!(s.object(library[1]).unwrap().card.name, "Plains");
}

/// Moment of Truth with only two cards in the library: one to hand, one to
/// the graveyard.
#[test]
fn moment_of_truth_with_two_cards_in_the_library() {
    let s = Scenario::new()
        .hand(P0, &[MOMENT_OF_TRUTH])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_TRUTH,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    // The one card left goes to the graveyard.
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.player(P0).library.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2, "the spell and the Island");
}

/// Omen Hawker: "{T}: Add {C}{U}. Spend this mana only to activate
/// abilities."
#[test]
fn omen_hawker_adds_mana_for_abilities_only() {
    let s = Scenario::new()
        .battlefield(P0, &[OMEN_HAWKER, FURTIVE_ANALYST])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .hand(P0, &[ISLAND])
        .build();
    let hawker = s.find_on_battlefield(P0, &OMEN_HAWKER).unwrap();
    let s = activate_for_mana(&s, P0, hawker, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    // It can't cast a spell...
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    // ...but it pays for an ability.
    let analyst = s.find_on_battlefield(P0, &FURTIVE_ANALYST).unwrap();
    let index = ability_index(&s, analyst, "Draw a card, then discard");
    assert!(activate(&s, P0, analyst, index, vec![], Payment::from_pool()).is_ok());
}

/// Oracle of Tragedy: loot when it enters.
#[test]
fn oracle_of_tragedy_loots_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[ORACLE_OF_TRAGEDY, ISLAND])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ORACLE_OF_TRAGEDY,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Oracle of Tragedy: when it dies, shuffle up to four cards with mana value
/// 3 or greater from your graveyard into your library.
#[test]
fn oracle_of_tragedy_shuffles_expensive_cards_into_the_library_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ORACLE_OF_TRAGEDY])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, COLOSSAL_DREADMAW])
        .hand(P0, &[DOOM_BLADE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let oracle = s.find_on_battlefield(P0, &ORACLE_OF_TRAGEDY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(oracle)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let angel = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Serra Angel")
        .unwrap();
    let dreadmaw = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Colossal Dreadmaw")
        .unwrap();
    let bears = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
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
        "mana value 2 is too low"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Object(dreadmaw)],
    ));
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(find_in_library(&s, P0, &SERRA_ANGEL).is_some());
    assert!(find_in_library(&s, P0, &COLOSSAL_DREADMAW).is_some());
}

/// Order of the Mirror: transforming ({3}{W/P}) into Order of the Alabaster
/// Host, which shrinks each creature blocking it by -1/-1.
#[test]
fn order_of_the_mirror_transforms_and_shrinks_its_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[ORDER_OF_THE_MIRROR_ORDER_OF_THE_ALABASTER_HOST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let order = s
        .find_on_battlefield(P0, &ORDER_OF_THE_MIRROR_ORDER_OF_THE_ALABASTER_HOST)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, order, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, order, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, order), "Order of the Alabaster Host");
    assert_eq!((s.power(order), s.toughness(order)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[order], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, order);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
}

/// Preening Champion: a 1/1 blue and red Elemental token.
#[test]
fn preening_champion_creates_an_elemental() {
    let s = Scenario::new()
        .hand(P0, &[PREENING_CHAMPION])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREENING_CHAMPION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let token = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    let colors = s.characteristics(token).unwrap().colors.clone();
    assert!(colors.contains(&Color::Blue) && colors.contains(&Color::Red));
}

/// Protocol Knight: taps the creature, and stuns it only if you control
/// another Knight.
#[test]
fn protocol_knight_stuns_only_with_another_knight() {
    for (other_knight, stun) in [(false, 0), (true, 1)] {
        let mut sc = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[PROTOCOL_KNIGHT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 3);
        if other_knight {
            sc = sc.battlefield(P0, &[ZHALFIRIN_LANCER]);
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &PROTOCOL_KNIGHT,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        assert!(s.object(bears).unwrap().tapped);
        assert_eq!(
            s.object(bears)
                .unwrap()
                .counter(&CounterKind::Named("stun".into())),
            stun
        );
    }
}

/// Rona, Herald of Invasion: untaps when you cast a legendary spell; loots
/// by tapping.
#[test]
fn rona_herald_untaps_for_a_legendary_spell_and_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR])
        .hand(P0, &[ELESH_NORN_THE_ARGENT_ETCHINGS, ISLAND])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let rona = s
        .find_on_battlefield(P0, &RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR)
        .unwrap();
    let index = ability_index(&s, rona, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, rona, index, vec![], Payment::from_pool()).unwrap());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.object(rona).unwrap().tapped);
    let s = cast(
        &s,
        P0,
        &ELESH_NORN_THE_ARGENT_ETCHINGS,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(!s.object(rona).unwrap().tapped);
}

/// Rona, Tolarian Obliterator: when a source deals damage to it, that
/// source's controller exiles a card from their hand at random; a land may
/// be put onto the battlefield under Rona's controller.
#[test]
fn rona_obliterator_steals_a_land_from_the_damaging_players_hand() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR])
        .hand(P1, &[SHOCK, FOREST])
        .mana(P1, ManaType::Red, 1)
        .build();
    let rona = s
        .find_on_battlefield(P0, &RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(rona)],
        Payment::from_pool(),
    ));
    // The trigger.
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_none());
}

/// Rona, Tolarian Obliterator: a nonland card may be cast free instead.
#[test]
fn rona_obliterator_may_cast_a_nonland_card_for_free() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR])
        .hand(P1, &[SHOCK, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 1)
        .build();
    let rona = s
        .find_on_battlefield(P0, &RONA_HERALD_OF_INVASION_RONA_TOLARIAN_OBLITERATOR)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(rona)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Saiba Cryptomancer: flash; backup 1 granting hexproof.
#[test]
fn saiba_cryptomancer_backs_up_with_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SAIBA_CRYPTOMANCER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAIBA_CRYPTOMANCER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Hexproof));
}

/// See Double, copy mode: copy target spell.
#[test]
fn see_double_copies_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SEE_DOUBLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SEE_DOUBLE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.stack.len(), 2, "the Bolt and its copy");
}

/// See Double, token mode.
#[test]
fn see_double_copies_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SEE_DOUBLE])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SEE_DOUBLE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    let copy = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
}

/// See Double: with eight or more cards in an opponent's graveyard you may
/// choose both modes; without them only one.
#[test]
fn see_double_chooses_both_with_eight_cards_in_their_graveyard() {
    let build = |graveyard: usize| {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .graveyard(P1, &vec![FOREST; graveyard])
            .hand(P0, &[LIGHTNING_BOLT, SEE_DOUBLE])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    for (graveyard, both) in [(7, false), (8, true)] {
        let s = build(graveyard);
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let see_double = s.find_in_hand(P0, &SEE_DOUBLE).unwrap();
        let attempt = apply(
            &s,
            GameAction::cast(P0, see_double)
                .targets(vec![Target::Object(bolt), Target::Object(angel)])
                .payment(Payment::from_pool())
                .modes(vec![0, 1])
                .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(attempt.is_ok(), both, "{graveyard} cards: {attempt:?}");
    }
}

/// Skyclave Aerialist: transforming ({4}{G/P}) into Skyclave Invader looks at
/// the top card: a land may go onto the battlefield.
#[test]
fn skyclave_invader_puts_a_land_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYCLAVE_AERIALIST_SKYCLAVE_INVADER])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let aerialist = s
        .find_on_battlefield(P0, &SKYCLAVE_AERIALIST_SKYCLAVE_INVADER)
        .unwrap();
    let index = ability_index(&s, aerialist, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, aerialist, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, aerialist), "Skyclave Invader");
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

/// Skyclave Invader: a card that isn't a land goes to your hand.
#[test]
fn skyclave_invader_puts_a_nonland_card_into_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYCLAVE_AERIALIST_SKYCLAVE_INVADER])
        .library(P0, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let aerialist = s
        .find_on_battlefield(P0, &SKYCLAVE_AERIALIST_SKYCLAVE_INVADER)
        .unwrap();
    let index = ability_index(&s, aerialist, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, aerialist, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Skyclave Invader: a land the player declines to put onto the battlefield
/// goes to hand.
#[test]
fn skyclave_invader_puts_a_declined_land_into_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYCLAVE_AERIALIST_SKYCLAVE_INVADER])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let aerialist = s
        .find_on_battlefield(P0, &SKYCLAVE_AERIALIST_SKYCLAVE_INVADER)
        .unwrap();
    let index = ability_index(&s, aerialist, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, aerialist, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Stasis Field: the creature has base power and toughness 0/2, defender,
/// and loses its other abilities.
#[test]
fn stasis_field_shrinks_and_strips_the_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[STASIS_FIELD])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STASIS_FIELD,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(2)));
    assert!(s.has_keyword(angel, Keyword::Defender));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

/// Thunderhead Squadron: convoke, flying.
#[test]
fn thunderhead_squadron_convokes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[THUNDERHEAD_SQUADRON])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let tapped: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THUNDERHEAD_SQUADRON,
        vec![],
        convoking(tapped),
    ));
    let squadron = s.find_on_battlefield(P0, &THUNDERHEAD_SQUADRON).unwrap();
    assert!(s.has_keyword(squadron, Keyword::Flying));
}

/// Tidal Terror: tapping two other untapped creatures makes it unblockable
/// this turn; with fewer, nothing is asked.
#[test]
fn tidal_terror_taps_two_creatures_to_become_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDAL_TERROR, GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let terror = s.find_on_battlefield(P0, &TIDAL_TERROR).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[terror], P1);
    let s = resolve_top(&s);
    // "You may tap": yes, and both creatures are the only choice.
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        choose(&s, P0, vec![bears, cub])
    } else {
        s
    };
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: terror
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Tidal Terror: "Islandcycling {2}".
#[test]
fn tidal_terror_islandcycling() {
    let s = Scenario::new()
        .hand(P0, &[TIDAL_TERROR])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &TIDAL_TERROR).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, card, index)
            .payment(Payment::from_pool())
            .build(),
    ));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Transcendent Message: draw X cards; a blue creature convoking pays for one
/// of the {U}.
#[test]
fn transcendent_message_draws_x_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[PREENING_CHAMPION])
        .hand(P0, &[TRANSCENDENT_MESSAGE])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let champion = s.find_on_battlefield(P0, &PREENING_CHAMPION).unwrap();
    // X = 1: {1}{U}{U}{U}{U}.
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TRANSCENDENT_MESSAGE,
        vec![],
        1,
        convoking(vec![champion]),
    ));
    assert!(s.object(champion).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Wicked Slumber: taps up to two target creatures and puts two stun counters
/// among them, as it resolves ("either of them" twice).
#[test]
fn wicked_slumber_taps_and_stuns() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[WICKED_SLUMBER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &WICKED_SLUMBER,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The first stun counter on the bears, the second on the bears too.
    let s = choose(&s, P0, vec![bears]);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        2
    );
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        0
    );
}

/// Xerex Strobe-Knight: creates a Knight token only if you've cast two or
/// more spells this turn.
#[test]
fn xerex_strobe_knight_makes_a_knight_after_two_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[XEREX_STROBE_KNIGHT])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let xerex = s.find_on_battlefield(P0, &XEREX_STROBE_KNIGHT).unwrap();
    let index = ability_index(&s, xerex, "Create a 2/2 white and blue Knight");
    assert!(activate(&s, P0, xerex, index, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(activate(&s, P0, xerex, index, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&activate(&s, P0, xerex, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Knight Token").is_some());
}

/// Zhalfirin Shapecraft: base power and toughness 4/3 until end of turn, and
/// you draw a card.
#[test]
fn zhalfirin_shapecraft_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ZHALFIRIN_SHAPECRAFT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZHALFIRIN_SHAPECRAFT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Interdisciplinary Mascot: look at the top four, put one in hand, the rest
/// on the bottom; ward {3}.
#[test]
fn interdisciplinary_mascot_takes_one_of_the_top_four() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, SAVANNAH_LIONS])
        .hand(P0, &[INTERDISCIPLINARY_MASCOT])
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let tapped: Vec<ObjectId> = [GRIZZLY_BEARS, BEAR_CUB, SAVANNAH_LIONS]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTERDISCIPLINARY_MASCOT,
        vec![],
        convoking(tapped),
    ));
    let s = resolve_top(&s);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    // The other three of the top four went below the untouched Mountain.
    assert_eq!(s.player(P0).library.len(), 4);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Mountain");
}

/// Referee Squad: taps target creature an opponent controls and stuns it.
#[test]
fn referee_squad_taps_and_stuns() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[REFEREE_SQUAD])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &REFEREE_SQUAD, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::Named("stun".into())),
        1
    );
}

/// Zephyr Winder: untap up to one target creature when it deals combat damage
/// to a player.
#[test]
fn zephyr_winder_untaps_a_creature_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ZEPHYR_WINDER])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .build();
    let winder = s.find_on_battlefield(P0, &ZEPHYR_WINDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[winder], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(!s.object(bears).unwrap().tapped);
}

/// See Double on a Room spell: the token the copy becomes enters with the
/// door of the half that was cast unlocked (709.5, 707.10f).
#[test]
fn see_double_copies_a_room_with_its_door_unlocked() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM, SEE_DOUBLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let first = SplitHalf::Left;
    let s = cast_room_half(
        &s,
        P0,
        &BOTTOMLESS_POOL_LOCKER_ROOM,
        first,
        vec![],
        Payment::from_pool(),
    );
    let spell = vec![Target::Object(spell_at(&s, 0))];
    let see = Some(0);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SEE_DOUBLE,
        spell,
        Payment::from_pool(),
        see,
    ));
    // The copy resolves: its door is unlocked, so "when you unlock this
    // door" triggers.
    let s = resolve_top(&s);
    let bear = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}
