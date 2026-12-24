//! Behaviour tests for the blue Wilds of Eldraine (WOE) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Ingenious Prodigy: "This creature enters with X +1/+1 counters on it."
/// and "At the beginning of your upkeep, if this creature has one or more
/// +1/+1 counters on it, you may remove a +1/+1 counter from it. If you
/// do, draw a card."
#[test]
fn ingenious_prodigy_trades_counters_for_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[INGENIOUS_PRODIGY])
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &INGENIOUS_PRODIGY,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let prodigy = s.find_on_battlefield(P0, &INGENIOUS_PRODIGY).unwrap();
    assert_eq!(s.power(prodigy), Some(2));

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[INGENIOUS_PRODIGY])
        .counters(P0, &INGENIOUS_PRODIGY, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let prodigy = s.find_on_battlefield(P0, &INGENIOUS_PRODIGY).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let hand = s.player(P0).hand.len();
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.power(prodigy), Some(0));
    // No counters left: it doesn't trigger next upkeep.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert!(
        s.history
            .this_turn
            .iter()
            .all(|e| !matches!(e, GameEvent::AbilityTriggered { .. }))
    );
}

/// Ingenious Prodigy has skulk: a creature with greater power can't block
/// it.
#[test]
fn ingenious_prodigy_has_skulk() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[INGENIOUS_PRODIGY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let prodigy = s.find_on_battlefield(P1, &INGENIOUS_PRODIGY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[prodigy], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: prodigy,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "a 2/2 has greater power than a 0/1");
}

/// Asinine Antics: "For each creature your opponents control, create a
/// Cursed Role token attached to that creature." The Roles are yours; your
/// own creatures get none.
#[test]
fn asinine_antics_curses_each_creature_your_opponents_control() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 4)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[ASININE_ANTICS])
        .build();

    let s = resolve_top(&cast(&s, P0, &ASININE_ANTICS, vec![], Payment::from_pool()));

    for id in s
        .find_all_on_battlefield(P1, &SERRA_ANGEL)
        .into_iter()
        .chain(s.find_all_on_battlefield(P1, &GRIZZLY_BEARS))
    {
        let card = s.characteristics(id).unwrap();
        assert_eq!((card.power, card.toughness), (Some(1), Some(1)));
    }
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.characteristics(mine).unwrap().power, Some(4));
    let cursed: Vec<_> = s
        .battlefield
        .iter()
        .filter_map(|id| s.object(*id))
        .filter(|o| o.card.name == "Cursed")
        .collect();
    assert_eq!(cursed.len(), 2);
    assert!(cursed.iter().all(|o| o.controller == P0));
}

/// Ice Out: "Bargain. This spell costs {1} less to cast if it's bargained.
/// Counter target spell."
#[test]
fn ice_out_costs_one_less_bargained() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .hand(P0, &[GRIZZLY_BEARS, ICE_OUT])
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &ICE_OUT,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err(),
        "{{1}}{{U}}{{U}} unbargained"
    );
    let bargained = Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(bell),
        ],
        ..Payment::from_pool()
    };

    let s = resolve_top(&cast(
        &s,
        P0,
        &ICE_OUT,
        vec![Target::Object(spell)],
        bargained,
    ));

    assert!(s.stack.is_empty());
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "countered"
    );
}

/// Icewrought Sentry: "Whenever this creature attacks, you may pay {1}{U}.
/// When you do, tap target creature an opponent controls." and "Whenever
/// you tap an untapped creature an opponent controls, this creature gets
/// +2/+1 until end of turn."
#[test]
fn icewrought_sentry_taps_a_blocker_and_grows() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ICEWROUGHT_SENTRY, ISLAND, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let sentry = s.find_on_battlefield(P0, &ICEWROUGHT_SENTRY).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[sentry], P1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&islands)));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped);

    let s = resolve_top(&s);

    let card = s.characteristics(sentry).unwrap();
    assert_eq!((card.power, card.toughness), (Some(4), Some(4)));
}

/// Icewrought Sentry: a creature an opponent taps (attacking with it) isn't
/// one you tapped.
#[test]
fn icewrought_sentry_ignores_creatures_an_opponent_taps() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ICEWROUGHT_SENTRY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();

    let s = attack(&s, P1, &[bears], P0);

    assert!(s.stack.is_empty());
}

/// Asinine Antics: "You may cast this spell as though it had flash if you
/// pay {2} more to cast it."
#[test]
fn asinine_antics_can_be_cast_at_instant_speed_for_two_more() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 6)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ASININE_ANTICS])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let flash = Payment {
        additional: vec![AdditionalCost::FlashSurcharge],
        ..Payment::from_pool()
    };

    let s = resolve_top(&cast(&s, P0, &ASININE_ANTICS, vec![], flash));

    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.characteristics(bears).unwrap().power, Some(1));
}

/// A target choice for a trigger put on the stack: answered when the engine
/// asks for it.
fn targets_if_asked(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    }
}

fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Bargain (702.166): sacrificing `permanent` as an optional additional cost.
fn bargain_with(permanent: ObjectId) -> Payment {
    Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(permanent),
        ],
        ..Payment::from_pool()
    }
}

fn stun_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

/// Aquatic Alchemist: "Whenever you cast your first instant or sorcery spell
/// each turn, this creature gets +2/+0 until end of turn."
#[test]
fn aquatic_alchemist_pumps_only_for_the_first_instant_or_sorcery_each_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[AQUATIC_ALCHEMIST_BUBBLE_UP])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let alchemist = s
        .find_on_battlefield(P0, &AQUATIC_ALCHEMIST_BUBBLE_UP)
        .unwrap();
    // A creature spell doesn't trigger it.
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(alchemist), Some(1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(alchemist), Some(3));
    let s = resolve_top(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(alchemist), Some(3), "no second trigger");
    assert!(s.stack.is_empty());
}

/// Bubble Up: "Put target instant or sorcery card from your graveyard on top
/// of your library."
#[test]
fn bubble_up_puts_an_instant_or_sorcery_on_top_of_the_library() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P0, &[AQUATIC_ALCHEMIST_BUBBLE_UP])
        .library(P0, &[ISLAND])
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &AQUATIC_ALCHEMIST_BUBBLE_UP).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Lightning Bolt");
}

/// Archive Dragon: "Flying. Ward {2}. When this creature enters, scry 2."
#[test]
fn archive_dragon_scries_when_it_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 6)
        .hand(P0, &[ARCHIVE_DRAGON])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &ARCHIVE_DRAGON, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Archive Dragon's ward {2}: an opponent's spell targeting it is countered
/// unless they pay.
#[test]
fn archive_dragon_has_ward_two() {
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .mana(P1, ManaType::Red, 3)
            .battlefield(P0, &[ARCHIVE_DRAGON])
            .hand(P1, &[LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup();
    let dragon = s.find_on_battlefield(P0, &ARCHIVE_DRAGON).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty(), "the Bolt was countered");
    assert_eq!(s.object(dragon).unwrap().damage, 0);

    let s = setup();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(
            s.find_on_battlefield(P0, &ARCHIVE_DRAGON).unwrap(),
        )],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    let dragon = s.find_on_battlefield(P0, &ARCHIVE_DRAGON).unwrap();
    assert_eq!(s.object(dragon).unwrap().damage, 3);
}

/// Entry Denied: "Return target creature you don't control with mana value 3
/// or less to its owner's hand."
#[test]
fn entry_denied_bounces_a_cheap_creature_then_the_gatekeeper_is_cast() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 8)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[BELUNAS_GATEKEEPER_ENTRY_DENIED])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &BELUNAS_GATEKEEPER_ENTRY_DENIED)
        .unwrap();
    for bad in [mine, angel] {
        assert!(
            cast_adventure(
                &s,
                P0,
                card,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let gatekeeper = exiled(&s, &BELUNAS_GATEKEEPER_ENTRY_DENIED);
    let s = resolve_top(&cast_from(&s, P0, gatekeeper, vec![], Payment::from_pool()).unwrap());
    let g = s
        .find_on_battlefield(P0, &BELUNAS_GATEKEEPER_ENTRY_DENIED)
        .unwrap();
    assert_eq!((s.power(g), s.toughness(g)), (Some(6), Some(5)));
}

/// Bitter Chill: "When this Aura enters, tap enchanted creature. Enchanted
/// creature doesn't untap during its controller's untap step."
#[test]
fn bitter_chill_taps_and_keeps_the_creature_tapped() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BITTER_CHILL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BITTER_CHILL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
}

/// Bitter Chill: "When this Aura is put into a graveyard from the
/// battlefield, you may pay {1}. If you do, scry 1, then draw a card."
#[test]
fn bitter_chill_leaving_may_pay_to_scry_and_draw() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::White, 3)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(P0, &BITTER_CHILL, P1, &GRIZZLY_BEARS)
            .hand(P0, &[DISENCHANT])
            .library(P0, &[ISLAND, PLAINS])
            .build()
    };
    let s = setup();
    let aura = s.find_on_battlefield(P0, &BITTER_CHILL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = keep_all(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());

    let s = setup();
    let aura = s.find_on_battlefield(P0, &BITTER_CHILL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
    assert!(s.pending.is_none());
}

/// Chancellor of Tales: "Whenever you cast an Adventure spell, you may copy
/// it. You may choose new targets for the copy."
#[test]
fn chancellor_of_tales_copies_an_adventure_spell() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[CHANCELLOR_OF_TALES, GRIZZLY_BEARS])
        .hand(P0, &[CHEEKY_HOUSE_MOUSE_SQUEAK_BY])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &CHEEKY_HOUSE_MOUSE_SQUEAK_BY).unwrap();
    let s = cast_adventure(
        &s,
        P0,
        card,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // The copy keeps its target unless new ones are chosen.
    let mut s = s;
    for _ in 0..4 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => act(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)],
                },
            ),
            Some(_) => panic!("unexpected decision {:?}", s.pending),
            None => resolve_top(&s),
        };
    }
    // The original and the copy each give +1/+1.
    assert_eq!(s.power(bears), Some(4));
}

/// Chancellor of Tales: a spell that isn't an Adventure doesn't trigger it.
#[test]
fn chancellor_of_tales_ignores_other_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield(P0, &[CHANCELLOR_OF_TALES])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "only the creature spell");
}

/// Diminisher Witch: "When this creature enters, if it was bargained, create
/// a Cursed Role token attached to target creature an opponent controls."
#[test]
fn diminisher_witch_curses_a_creature_only_when_bargained() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Blue, 3)
            .battlefield(P0, &[FOUNTAINPORT_BELL])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[DIMINISHER_WITCH])
            .build()
    };
    let s = setup();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let s = resolve_top(&cast(&s, P0, &DIMINISHER_WITCH, vec![], bargain_with(bell)));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    assert!(s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_none());

    let s = setup();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIMINISHER_WITCH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no trigger without bargain");
    assert!(s.find_on_battlefield_named(P0, "Cursed").is_none());
}

/// Disdainful Stroke: "Counter target spell with mana value 4 or greater."
#[test]
fn disdainful_stroke_counters_only_big_spells() {
    let setup = |card: OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .mana(P1, ManaType::White, 5)
            .mana(P0, ManaType::Blue, 2)
            .hand(P1, std::slice::from_ref(&card))
            .hand(P0, &[DISDAINFUL_STROKE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = cast(&s, P1, &card, vec![], Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let s = setup(SERRA_ANGEL);
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISDAINFUL_STROKE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    let s = setup(SAVANNAH_LIONS);
    let spell = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &DISDAINFUL_STROKE,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 1"
    );
}

/// Farsight Ritual: "Look at the top four cards of your library. If this spell
/// was bargained, look at the top eight cards of your library instead. Put
/// two of them into your hand and the rest on the bottom of your library in
/// a random order."
#[test]
fn farsight_ritual_looks_at_four_or_eight_cards() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Blue, 4)
            .battlefield(P0, &[FOUNTAINPORT_BELL])
            .hand(P0, &[FARSIGHT_RITUAL])
            .library(
                P0,
                &[
                    ISLAND, PLAINS, SWAMP, MOUNTAIN, FOREST, ISLAND, PLAINS, SWAMP, MOUNTAIN,
                    FOREST,
                ],
            )
            .build()
    };
    let s = setup();
    let top: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FARSIGHT_RITUAL,
        vec![],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::ChooseCards {
                    candidates,
                    min: 2,
                    max: 2,
                    ..
                },
            ..
        }) => assert_eq!(candidates.len(), 4),
        other => panic!("expected a choice, got {other:?}"),
    }
    let s = choose(&s, P0, top.clone());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 8);

    let s = setup();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let s = resolve_top(&cast(&s, P0, &FARSIGHT_RITUAL, vec![], bargain_with(bell)));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates.len(), 8),
        other => panic!("expected a choice, got {other:?}"),
    }
}

/// Freeze in Place: "Tap target creature an opponent controls and put three
/// stun counters on it. Scry 2."
#[test]
fn freeze_in_place_taps_and_puts_three_stun_counters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FREEZE_IN_PLACE])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FREEZE_IN_PLACE,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FREEZE_IN_PLACE,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.object(theirs).unwrap().tapped);
    assert_eq!(stun_counters(&s, theirs), 3);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Galvanic Giant: "Whenever you cast a spell with mana value 5 or greater,
/// tap target creature an opponent controls and put a stun counter on it."
#[test]
fn galvanic_giant_stuns_when_you_cast_a_big_spell() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 7)
        .battlefield(P0, &[GALVANIC_GIANT_STORM_READING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // A cheap spell doesn't trigger it.
    let cheap = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    assert_eq!(cheap.stack.len(), 1);
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = targets_if_asked(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(stun_counters(&s, bears), 1);
}

/// Storm Reading: "Draw four cards, then discard two cards."
#[test]
fn storm_reading_draws_four_and_discards_two() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 7)
        .hand(P0, &[GALVANIC_GIANT_STORM_READING])
        .unknown_library(P0, 10)
        .build();
    let card = s.find_in_hand(P0, &GALVANIC_GIANT_STORM_READING).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Extraordinary Journey: "When this enchantment enters, exile up to X
/// target creatures. For each of those cards, its owner may play it for as
/// long as it remains exiled. Whenever one or more nontoken creatures enter,
/// if one or more of them entered from exile or was cast from exile, you
/// draw a card."
#[test]
fn extraordinary_journey_exiles_creatures_and_draws_when_they_are_cast() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[EXTRAORDINARY_JOURNEY])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EXTRAORDINARY_JOURNEY,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(elves), Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    // I cast my own creature from exile: it entered from exile, so I draw.
    let hand = s.player(P0).hand.len();
    let card = exiled(&s, &LLANOWAR_ELVES);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Extraordinary Journey: a creature entering from exile without being cast
/// (flickered) counts too; "this ability triggers only once each turn"; a
/// creature cast from the hand doesn't count.
#[test]
fn extraordinary_journey_draws_once_each_turn_for_creatures_from_exile() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                EXTRAORDINARY_JOURNEY,
                SERRA_ANGEL,
                HILL_GIANT,
                FOREST,
                FOREST,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[CLOUDSHIFT, CLOUDSHIFT, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .build();
    let hand = s.player(P0).hand.len();
    // Cast from the hand: no draw.
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&forests),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), hand - 1);
    // Flickered: entered from exile, draw.
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(angel)],
        Payment::tap(&plains[..1]),
    ));
    assert_eq!(s.stack.len(), 1, "the Journey's trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand - 1);
    // The second time this turn: no trigger.
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![Target::Object(giant)],
        Payment::tap(&plains[1..]),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(s.player(P0).hand.len(), hand - 2);
}

/// Extraordinary Journey: the opponent may play their own exiled creature, and
/// the Journey's controller still draws.
#[test]
fn extraordinary_journey_lets_the_owner_play_the_creature_and_you_draw() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 4)
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .hand(P0, &[EXTRAORDINARY_JOURNEY])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EXTRAORDINARY_JOURNEY,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let hand = s.player(P0).hand.len();
    let card = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::tap(&forests)).unwrap());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), hand + 1, "you draw, not them");
}

/// Gadwick's First Duel: "I — Create a Cursed Role token attached to up to
/// one target creature."
#[test]
fn gadwicks_first_duel_chapter_one_curses_a_creature() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Blue, 2)
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[GADWICKS_FIRST_DUEL])
            .build()
    };
    let s = setup();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GADWICKS_FIRST_DUEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &GADWICKS_FIRST_DUEL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![]));
    assert!(s.find_on_battlefield_named(P0, "Cursed").is_none());
}

/// Gadwick's First Duel: "II — Scry 2."
#[test]
fn gadwicks_first_duel_chapter_two_scries() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[GADWICKS_FIRST_DUEL])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Gadwick's First Duel: "III — When you next cast an instant or sorcery
/// spell with mana value 3 or less this turn, copy that spell. You may
/// choose new targets for the copy."
#[test]
fn gadwicks_first_duel_chapter_three_copies_your_next_cheap_spell() {
    let s = Scenario::new()
        .step(Step::Draw)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[GADWICKS_FIRST_DUEL])
        .counters(P0, &GADWICKS_FIRST_DUEL, CounterKind::lore(), 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_top(&s);
    // The delayed trigger is waiting: the next cheap spell is copied.
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let mut s = s;
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => act(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Player(P1)],
                },
            ),
            Some(_) => panic!("unexpected decision {:?}", s.pending),
            None if s.stack.is_empty() => break,
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 14, "the Bolt and its copy");
}

/// Horned Loch-Whale: "Flash. Ward {2}. This creature enters tapped unless
/// it's your turn."
#[test]
fn horned_loch_whale_enters_tapped_unless_it_is_your_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 6)
        .hand(P0, &[HORNED_LOCH_WHALE_LAGOON_BREACH])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HORNED_LOCH_WHALE_LAGOON_BREACH,
        vec![],
        Payment::from_pool(),
    ));
    let whale = s
        .find_on_battlefield(P0, &HORNED_LOCH_WHALE_LAGOON_BREACH)
        .unwrap();
    assert!(!s.object(whale).unwrap().tapped);

    // With flash on the opponent's turn it enters tapped.
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 6)
        .hand(P0, &[HORNED_LOCH_WHALE_LAGOON_BREACH])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HORNED_LOCH_WHALE_LAGOON_BREACH,
        vec![],
        Payment::from_pool(),
    ));
    let whale = s
        .find_on_battlefield(P0, &HORNED_LOCH_WHALE_LAGOON_BREACH)
        .unwrap();
    assert!(s.object(whale).unwrap().tapped);
}

/// Lagoon Breach: "The owner of target attacking creature you don't control
/// puts it on their choice of the top or bottom of their library."
#[test]
fn lagoon_breach_lets_the_owner_choose_top_or_bottom() {
    let setup = || {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .mana(P0, ManaType::Blue, 2)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[HORNED_LOCH_WHALE_LAGOON_BREACH])
            .library(P1, &[ISLAND, PLAINS])
            .unknown_library(P0, 3)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = attack(&s, P1, &[giant], P0);
        let s = act(&s, GameAction::pass(P1));
        (s, giant)
    };
    let (s, giant) = setup();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &HORNED_LOCH_WHALE_LAGOON_BREACH)
        .unwrap();
    // Not an attacking creature.
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P1, 0);
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant");

    let (s, giant) = setup();
    let card = s
        .find_in_hand(P0, &HORNED_LOCH_WHALE_LAGOON_BREACH)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P1, 1);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Hill Giant");
}

/// Into the Fae Court: "Draw three cards. Create a 1/1 blue Faerie creature
/// token with flying and 'This token can block only creatures with flying.'"
#[test]
fn into_the_fae_court_draws_three_and_makes_a_faerie() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 5)
        .hand(P0, &[INTO_THE_FAE_COURT])
        .unknown_library(P0, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_FAE_COURT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    let faerie = s.find_on_battlefield_named(P0, "Faerie Token").unwrap();
    assert_eq!((s.power(faerie), s.toughness(faerie)), (Some(1), Some(1)));
    assert!(s.has_keyword(faerie, Keyword::Flying));
}

/// The Faerie token can block only creatures with flying.
#[test]
fn the_fae_court_faerie_can_block_only_fliers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            cards::token(&cards::token_ids::FAERIE_1_1_BLUE_FLYING_THIS_CREATURE_CAN).unwrap(),
        )
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let faerie = permanents_named(&s, P0, "Faerie Token")[0];
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[giant, angel], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: faerie,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(giant).is_err());
    assert!(try_block(angel).is_ok());
}

/// Johann's Stopgap: "This spell costs {2} less to cast if it's bargained.
/// Return target nonland permanent to its owner's hand. Draw a card."
#[test]
fn johanns_stopgap_costs_two_less_when_bargained() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .battlefield(P1, &[GRIZZLY_BEARS, PLAINS])
        .hand(P0, &[JOHANNS_STOPGAP])
        .library(P0, &[ISLAND])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &JOHANNS_STOPGAP,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "{{3}}{{U}} isn't affordable with two mana"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &JOHANNS_STOPGAP,
            vec![Target::Object(plains)],
            bargain_with(bell)
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &JOHANNS_STOPGAP,
        vec![Target::Object(bears)],
        bargain_with(bell),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Living Lectern: "{1}, Sacrifice this creature: Draw a card. Create a
/// Sorcerer Role token attached to up to one other target creature you
/// control. Activate only as a sorcery."
#[test]
fn living_lectern_sacrifices_to_draw_and_give_a_sorcerer_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[LIVING_LECTERN, GRIZZLY_BEARS])
        .library(P0, &[ISLAND])
        .build();
    let lectern = s.find_on_battlefield(P0, &LIVING_LECTERN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, lectern, "Sorcerer Role");
    // Not itself.
    assert!(
        activate(
            &s,
            P0,
            lectern,
            index,
            vec![Target::Object(lectern)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lectern,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &LIVING_LECTERN).is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let role = s.find_on_battlefield_named(P0, "Sorcerer").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
}

/// Living Lectern can be activated only as a sorcery.
#[test]
fn living_lectern_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[LIVING_LECTERN])
        .library(P0, &[ISLAND])
        .build();
    let lectern = s.find_on_battlefield(P0, &LIVING_LECTERN).unwrap();
    let index = ability_index(&s, lectern, "Sorcerer Role");
    assert!(activate(&s, P0, lectern, index, vec![], Payment::from_pool()).is_err());
}

/// Merfolk Coralsmith: "{1}: This creature gets +1/-1 until end of turn.
/// When this creature dies, scry 2."
#[test]
fn merfolk_coralsmith_pumps_and_scries_when_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P0, &[MERFOLK_CORALSMITH])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let smith = s.find_on_battlefield(P0, &MERFOLK_CORALSMITH).unwrap();
    let index = ability_index(&s, smith, "+1/-1");
    let s = resolve_top(&activate(&s, P0, smith, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(smith), s.toughness(smith)), (Some(3), Some(2)));
    let s = resolve_top(&activate(&s, P0, smith, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, smith, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &MERFOLK_CORALSMITH).is_none());
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Misleading Motes: "Target creature's owner puts it on their choice of the
/// top or bottom of their library."
#[test]
fn misleading_motes_lets_the_owner_choose_top_or_bottom() {
    for (choice, on_top) in [(0, true), (1, false)] {
        let s = Scenario::new()
            .mana(P0, ManaType::Blue, 4)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[MISLEADING_MOTES])
            .library(P1, &[ISLAND, PLAINS])
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MISLEADING_MOTES,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        let s = option(&s, P1, choice);
        let id = if on_top {
            s.player(P1).library[0]
        } else {
            *s.player(P1).library.last().unwrap()
        };
        assert_eq!(s.object(id).unwrap().card.name, "Grizzly Bears");
    }
}

/// Desperate Parry: "Target creature gets -4/-0 until end of turn."
#[test]
fn desperate_parry_shrinks_a_creatures_power() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 7)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OBYRAS_ATTENDANTS_DESPERATE_PARRY])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &OBYRAS_ATTENDANTS_DESPERATE_PARRY)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(-2));
    let attendants = exiled(&s, &OBYRAS_ATTENDANTS_DESPERATE_PARRY);
    let s = resolve_top(&cast_from(&s, P0, attendants, vec![], Payment::from_pool()).unwrap());
    let a = s
        .find_on_battlefield(P0, &OBYRAS_ATTENDANTS_DESPERATE_PARRY)
        .unwrap();
    assert!(s.has_keyword(a, Keyword::Flying));
}

/// Free the Fae: "Mill four cards. Then put an instant, sorcery, or Faerie
/// card from among the milled cards into your hand."
#[test]
fn free_the_fae_takes_an_instant_sorcery_or_faerie_from_the_milled_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[PICKLOCK_PRANKSTER_FREE_THE_FAE])
        .library(
            P0,
            &[
                PLAINS,
                LIGHTNING_BOLT,
                SNAREMASTER_SPRITE,
                GRIZZLY_BEARS,
                ISLAND,
            ],
        )
        .build();
    let card = s
        .find_in_hand(P0, &PICKLOCK_PRANKSTER_FREE_THE_FAE)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    let names: Vec<_> = candidates
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(candidates.len(), 2, "{names:?}: not the land or the Bears");
    let sprite = candidates
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Snaremaster Sprite")
        .unwrap();
    let s = choose(&s, P0, vec![sprite]);
    assert!(s.find_in_hand(P0, &SNAREMASTER_SPRITE).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Sleep-Cursed Faerie: "Flying, ward {2}. This creature enters tapped with
/// three stun counters on it. {1}{U}: Untap this creature."
#[test]
fn sleep_cursed_faerie_enters_tapped_with_stun_counters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[SLEEP_CURSED_FAERIE])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLEEP_CURSED_FAERIE,
        vec![],
        Payment::from_pool(),
    ));
    let faerie = s.find_on_battlefield(P0, &SLEEP_CURSED_FAERIE).unwrap();
    assert!(s.object(faerie).unwrap().tapped);
    assert_eq!(stun_counters(&s, faerie), 3);
    // Untapping removes a stun counter instead.
    let index = ability_index(&s, faerie, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, faerie, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(faerie).unwrap().tapped);
    assert_eq!(stun_counters(&s, faerie), 2);
}

/// Snaremaster Sprite: "When this creature enters, you may pay {2}. When you
/// do, tap target creature an opponent controls and put a stun counter on
/// it."
#[test]
fn snaremaster_sprite_pays_two_to_tap_and_stun() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Blue, 3)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SNAREMASTER_SPRITE])
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SNAREMASTER_SPRITE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(stun_counters(&s, bears), 1);

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &SNAREMASTER_SPRITE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
}

/// Spell Stutter: "Counter target spell unless its controller pays {2} plus
/// an additional {1} for each Faerie you control."
#[test]
fn spell_stutter_counts_your_faeries() {
    let setup = |faeries: bool| {
        let mut sc = Scenario::new()
            .active_player(P1)
            .mana(P1, ManaType::Green, 4)
            .mana(P0, ManaType::Blue, 2)
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SPELL_STUTTER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if faeries {
            sc = sc.battlefield(P0, &[SNAREMASTER_SPRITE]);
        }
        let s = sc.build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let spell = spell_at(&s, 0);
        let s = cast(
            &s,
            P0,
            &SPELL_STUTTER,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    // No Faerie: {2} saves it.
    let s = pay(&setup(false), P1, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // A Faerie makes it {3}: two mana isn't enough.
    let s = setup(true);
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = pay(&s, P1, None);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Splashy Spellcaster: "Whenever you cast an instant or sorcery spell,
/// create a Sorcerer Role token attached to up to one other target creature
/// you control."
#[test]
fn splashy_spellcaster_gives_a_sorcerer_role_when_you_cast_an_instant() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .battlefield(P0, &[SPLASHY_SPELLCASTER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .build();
    let caster = s.find_on_battlefield(P0, &SPLASHY_SPELLCASTER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Not itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(caster)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    let role = s.find_on_battlefield_named(P0, "Sorcerer").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
}

/// Stormkeld Prowler: "Whenever you cast a spell with mana value 5 or
/// greater, put two +1/+1 counters on this creature."
#[test]
fn stormkeld_prowler_grows_when_you_cast_a_big_spell() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 6)
        .battlefield(P0, &[STORMKELD_PROWLER])
        .hand(P0, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let prowler = s.find_on_battlefield(P0, &STORMKELD_PROWLER).unwrap();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.power(prowler), Some(2));
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.power(prowler), Some(4));
}

/// Succumb to the Cold: "Tap one or two target creatures an opponent
/// controls. Put a stun counter on each of them."
#[test]
fn succumb_to_the_cold_stuns_one_or_two_creatures() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 6)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[SUCCUMB_TO_THE_COLD, SUCCUMB_TO_THE_COLD])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SUCCUMB_TO_THE_COLD,
            vec![Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let both = resolve_top(&cast(
        &s,
        P0,
        &SUCCUMB_TO_THE_COLD,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    for id in [bears, giant] {
        assert!(both.object(id).unwrap().tapped);
        assert_eq!(stun_counters(&both, id), 1);
    }
    let one = resolve_top(&cast(
        &s,
        P0,
        &SUCCUMB_TO_THE_COLD,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(one.object(giant).unwrap().tapped);
    assert!(!one.object(bears).unwrap().tapped);
}

/// Talion's Messenger: "Whenever you attack with one or more Faeries, draw a
/// card, then discard a card. When you discard a card this way, put a +1/+1
/// counter on target Faerie you control."
#[test]
fn talions_messenger_loots_and_grows_a_faerie_when_faeries_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TALIONS_MESSENGER])
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let messenger = s.find_on_battlefield(P0, &TALIONS_MESSENGER).unwrap();
    let s = attack(&s, P0, &[messenger], P1);
    let s = resolve_top(&s);
    // The only card in hand is the one just drawn: discarded at once, and
    // the reflexive trigger asks for its target.
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let s = choose_targets(&s, P0, vec![Target::Object(messenger)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(messenger), Some(2));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// "Target Faerie you control" is any Faerie permanent, a noncreature
/// (Kindred) one too.
#[test]
fn talions_messenger_may_put_the_counter_on_a_noncreature_faerie() {
    let mut kindred = CardDefinition::enchantment(OracleId::new("kindred-faerie"), "Kin", "{0}")
        .with_subtypes(&["Faerie"]);
    kindred.types.insert(0, CardType::Kindred);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TALIONS_MESSENGER])
        .permanent(P0, kindred)
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let messenger = s.find_on_battlefield(P0, &TALIONS_MESSENGER).unwrap();
    let kin = s.find_on_battlefield_named(P0, "Kin").unwrap();
    let s = attack(&s, P0, &[messenger], P1);
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(kin)]);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(kin).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Talion's Messenger doesn't trigger when no Faerie attacks.
#[test]
fn talions_messenger_ignores_attacks_without_faeries() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TALIONS_MESSENGER, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.stack.is_empty());
}

/// Tenacious Tomeseeker: "When this creature enters, if it was bargained,
/// return target instant or sorcery card from your graveyard to your hand."
#[test]
fn tenacious_tomeseeker_returns_a_spell_only_when_bargained() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Blue, 3)
            .battlefield(P0, &[FOUNTAINPORT_BELL])
            .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .hand(P0, &[TENACIOUS_TOMESEEKER])
            .build()
    };
    let s = setup();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TENACIOUS_TOMESEEKER,
        vec![],
        bargain_with(bell),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bolt)]));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &TENACIOUS_TOMESEEKER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
}

/// Croaking Curse: "Tap target creature. Create a Cursed Role token attached
/// to it."
#[test]
fn croaking_curse_taps_and_curses_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 6)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VANTRESS_TRANSMUTER_CROAKING_CURSE])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let card = s
        .find_in_hand(P0, &VANTRESS_TRANSMUTER_CROAKING_CURSE)
        .unwrap();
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
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    let transmuter = exiled(&s, &VANTRESS_TRANSMUTER_CROAKING_CURSE);
    let s = resolve_top(&cast_from(&s, P0, transmuter, vec![], Payment::from_pool()).unwrap());
    let t = s
        .find_on_battlefield(P0, &VANTRESS_TRANSMUTER_CROAKING_CURSE)
        .unwrap();
    assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(4)));
}

/// Virtue of Knowledge: "If a permanent entering causes a triggered ability
/// of a permanent you control to trigger, that ability triggers an additional
/// time."
#[test]
fn virtue_of_knowledge_doubles_enters_triggers() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[VIRTUE_OF_KNOWLEDGE_VANTRESS_VISIONS])
        .hand(P0, &[HOPEFUL_VIGIL])
        .build();
    let mut s = resolve_top(&cast(&s, P0, &HOPEFUL_VIGIL, vec![], Payment::from_pool()));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(permanents_named(&s, P0, "Knight Token").len(), 2);
}

/// Vantress Visions: "Copy target activated or triggered ability you
/// control."
#[test]
fn vantress_visions_copies_a_triggered_ability() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[HOPEFUL_VIGIL, VIRTUE_OF_KNOWLEDGE_VANTRESS_VISIONS])
        .build();
    let s = resolve_top(&cast(&s, P0, &HOPEFUL_VIGIL, vec![], Payment::from_pool()));
    let trigger = s.stack.last().unwrap().ability_id.unwrap();
    let visions = s
        .find_in_hand(P0, &VIRTUE_OF_KNOWLEDGE_VANTRESS_VISIONS)
        .unwrap();
    let mut s = cast_adventure(
        &s,
        P0,
        visions,
        vec![Target::Object(trigger)],
        Payment::from_pool(),
    )
    .unwrap();
    for _ in 0..8 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => act(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![],
                },
            ),
            Some(_) => panic!("unexpected decision {:?}", s.pending),
            None if s.stack.is_empty() => break,
            None => resolve_top(&s),
        };
    }
    assert_eq!(permanents_named(&s, P0, "Knight Token").len(), 2);
}

/// Water Wings: "Until end of turn, target creature you control has base
/// power and toughness 4/4 and gains flying and hexproof."
#[test]
fn water_wings_makes_a_creature_a_4_4_flier_with_hexproof() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WATER_WINGS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WATER_WINGS,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WATER_WINGS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
}

/// Elusive Otter: "Creatures with power less than this creature's power can't
/// block it."
#[test]
fn elusive_otter_cant_be_blocked_by_lesser_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ELUSIVE_OTTER_GROVES_BOUNTY])
        .counters(
            P0,
            &ELUSIVE_OTTER_GROVES_BOUNTY,
            CounterKind::PlusOnePlusOne,
            1,
        )
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let otter = s
        .find_on_battlefield(P0, &ELUSIVE_OTTER_GROVES_BOUNTY)
        .unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[otter], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: otter,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(elves).is_err(), "power 1 is less than 2");
    assert!(try_block(bears).is_ok(), "power 2 isn't");
}

/// Grove's Bounty: "Distribute X +1/+1 counters among any number of target
/// creatures you control."
#[test]
fn groves_bounty_distributes_counters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[ELUSIVE_OTTER_GROVES_BOUNTY])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let card = s.find_in_hand(P0, &ELUSIVE_OTTER_GROVES_BOUNTY).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .adventure(true)
            .x(3)
            .targets(vec![
                Target::Object(bears),
                Target::Object(bears),
                Target::Object(elves),
            ])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(elves), Some(2));
}

/// Rule 107.1c: "any number of target creatures" may be zero (X = 0 and no
/// targets): Grove's Bounty is still cast, and exiled on an adventure.
#[test]
fn groves_bounty_may_be_cast_with_no_targets() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[ELUSIVE_OTTER_GROVES_BOUNTY])
        .build();
    let card = s.find_in_hand(P0, &ELUSIVE_OTTER_GROVES_BOUNTY).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .adventure(true)
            .x(0)
            .targets(vec![])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(ELUSIVE_OTTER_GROVES_BOUNTY))
    );
}

/// Frolicking Familiar: "Whenever you cast an instant or sorcery spell, this
/// creature gets +1/+1 until end of turn."
#[test]
fn frolicking_familiar_grows_when_you_cast_an_instant() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[FROLICKING_FAMILIAR_BLOW_OFF_STEAM])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let familiar = s
        .find_on_battlefield(P0, &FROLICKING_FAMILIAR_BLOW_OFF_STEAM)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(familiar), Some(3));
}

/// Blow Off Steam: "deals 1 damage to any target."
#[test]
fn blow_off_steam_deals_one_damage() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[FROLICKING_FAMILIAR_BLOW_OFF_STEAM])
        .build();
    let card = s
        .find_in_hand(P0, &FROLICKING_FAMILIAR_BLOW_OFF_STEAM)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// Rip the Seams: "Destroy target tapped creature."
#[test]
fn rip_the_seams_destroys_only_a_tapped_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[THREADBIND_CLIQUE_RIP_THE_SEAMS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s
        .find_in_hand(P0, &THREADBIND_CLIQUE_RIP_THE_SEAMS)
        .unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Swift Spiral: "Exile target nontoken creature. Return it to the
/// battlefield under its owner's control at the beginning of the next end
/// step."
#[test]
fn swift_spiral_exiles_a_creature_until_the_next_end_step() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            cards::token(&cards::token_ids::KNIGHT_2_2_WHITE_VIGILANCE).unwrap(),
        )
        .hand(P0, &[TWINING_TWINS_SWIFT_SPIRAL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let knight = permanents_named(&s, P1, "Knight Token")[0];
    let card = s.find_in_hand(P0, &TWINING_TWINS_SWIFT_SPIRAL).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(knight)],
            Payment::from_pool()
        )
        .is_err(),
        "a token isn't a legal target"
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Faerie Slumber Party: "Return all creatures to their owners' hands. For
/// each opponent who controlled a creature returned this way, you create two
/// 1/1 blue Faerie creature tokens with flying and 'This token can block only
/// creatures with flying.'"
#[test]
fn faerie_slumber_party_makes_faeries_only_if_an_opponent_lost_a_creature() {
    let setup = |opponent_creature: bool| {
        let mut sc = Scenario::new()
            .mana(P0, ManaType::Blue, 6)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[FAERIE_SLUMBER_PARTY]);
        if opponent_creature {
            sc = sc.battlefield(P1, &[HILL_GIANT]);
        }
        resolve_top(&cast(
            &sc.build(),
            P0,
            &FAERIE_SLUMBER_PARTY,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = setup(true);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(permanents_named(&s, P0, "Faerie Token").len(), 2);

    let s = setup(false);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(permanents_named(&s, P0, "Faerie Token").is_empty());
}

/// Rowdy Research: "This spell costs {1} less to cast for each creature that
/// attacked this turn. Draw three cards."
#[test]
fn rowdy_research_costs_one_less_per_attacking_creature() {
    let setup = |attackers: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .mana(P0, ManaType::Blue, 5)
            .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
            .hand(P0, &[ROWDY_RESEARCH])
            .unknown_library(P0, 10)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
        attack(&s, P0, &[bears, elves][..attackers], P1)
    };
    assert!(
        try_cast(&setup(1), P0, &ROWDY_RESEARCH, vec![], Payment::from_pool()).is_err(),
        "{{5}}{{U}} is six mana"
    );
    let s = resolve_top(&cast(
        &setup(2),
        P0,
        &ROWDY_RESEARCH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Storyteller Pixie: "Whenever you cast an Adventure spell, draw a card."
#[test]
fn storyteller_pixie_draws_when_you_cast_an_adventure() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .battlefield(P0, &[STORYTELLER_PIXIE, GRIZZLY_BEARS])
        .hand(P0, &[CHEEKY_HOUSE_MOUSE_SQUEAK_BY])
        .library(P0, &[ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &CHEEKY_HOUSE_MOUSE_SQUEAK_BY).unwrap();
    let s = cast_adventure(
        &s,
        P0,
        card,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}
