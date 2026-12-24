//! Behaviour tests for the multicolored Bloomburrow (BLB) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Corpseberry Cultivator: "At the beginning of combat on your turn, you
/// may forage. Whenever you forage, put a +1/+1 counter on this creature."
#[test]
fn corpseberry_cultivator_grows_when_you_forage() {
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::PrecombatMain)
        .battlefield(P0, &[CORPSEBERRY_CULTIVATOR])
        .permanent(P0, cards::token(&cards::token_ids::FOOD).unwrap())
        .build();
    let cultivator = s.find_on_battlefield(P0, &CORPSEBERRY_CULTIVATOR).unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = choose(&option(&s, P0, 0), P0, vec![food]);
    assert_eq!(s.stack.len(), 1, "whenever you forage");
    let s = resolve_top(&s);
    assert_eq!(s.power(cultivator), Some(3));
}

fn zero_cost(name: &str, kind: CardType) -> CardDefinition {
    let card = match kind {
        CardType::Instant => CardDefinition::instant(OracleId::new(name), name, "{0}"),
        _ => CardDefinition::sorcery(OracleId::new(name), name, "{0}"),
    };
    card.spell(vec![], Effect::gain_life(1))
}

/// Alania, Divergent Storm: "Whenever you cast a spell, if it's the first
/// instant spell, the first sorcery spell, or the first Otter spell other
/// than Alania you've cast this turn, you may have target opponent draw a
/// card. If you do, copy that spell. You may choose new targets for the
/// copy."
#[test]
fn alania_copies_the_first_instant_and_the_first_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[ALANIA_DIVERGENT_STORM])
        .card_in_hand(P0, zero_cost("Instant A", CardType::Instant))
        .card_in_hand(P0, zero_cost("Instant B", CardType::Instant))
        .card_in_hand(P0, zero_cost("Sorcery A", CardType::Sorcery))
        .library(P1, &[FOREST, FOREST])
        .build();
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap()
    };
    let s = cast_named(&s, "Instant A");
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    // The trigger resolves: yes, the opponent draws and the spell is
    // copied; then the copy and the spell resolve.
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P1).hand.len(), 1, "the opponent drew");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22, "the spell and its copy");
    // Declined: no draw, no copy.
    let s = cast_named(&s, "Sorcery A");
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    // The second instant: no trigger.
    let s = cast_named(&s, "Instant B");
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1);
}

/// Alania: the trigger and its copy resolve even if the spell was countered
/// in response (the card's ruling; 707.10 with 608.2h: the spell as it last
/// existed on the stack).
#[test]
fn alania_copies_a_spell_countered_in_response() {
    let s = Scenario::new()
        .battlefield(P0, &[ALANIA_DIVERGENT_STORM])
        .card_in_hand(P0, zero_cost("Instant A", CardType::Instant))
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .library(P1, &[FOREST, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Instant A").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let spell = s.stack[0].source_object();
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "only Alania's trigger is left");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P1).hand.len(), 1, "the opponent drew");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21, "the copy resolved");
}

/// Clement, the Worrywort: "Whenever Clement or another creature you
/// control enters, return up to one target creature you control with
/// lesser mana value to its owner's hand." Grizzly Bears (2) entering can
/// return Savannah Lions (1), not Clement (3) or itself.
#[test]
fn clement_returns_a_creature_with_lesser_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[CLEMENT_THE_WORRYWORT, SAVANNAH_LIONS])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let clement = s.find_on_battlefield(P0, &CLEMENT_THE_WORRYWORT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    for refused in [clement, bears] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(refused)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Clement: "Frogs you control have '{T}: Add {G} or {U}. Spend this mana
/// only to cast a creature spell.'" Clement (a Frog) adds {G} for Llanowar
/// Elves, but its mana can't cast an instant.
#[test]
fn clement_gives_frogs_a_creature_mana_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[CLEMENT_THE_WORRYWORT])
        .hand(P0, &[LLANOWAR_ELVES, UNSUMMON])
        .build();
    let clement = s.find_on_battlefield(P0, &CLEMENT_THE_WORRYWORT).unwrap();
    let index = s
        .abilities_of(clement)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("a mana ability");
    let green = activate_for_mana(
        &s,
        P0,
        clement,
        index,
        Payment::from_pool(),
        ManaType::Green,
    )
    .unwrap();
    let elves = resolve_top(&cast(
        &green,
        P0,
        &LLANOWAR_ELVES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(elves.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());

    let blue =
        activate_for_mana(&s, P0, clement, index, Payment::from_pool(), ManaType::Blue).unwrap();
    assert!(
        try_cast(
            &blue,
            P0,
            &UNSUMMON,
            vec![Target::Object(clement)],
            Payment::from_pool(),
        )
        .is_err(),
        "only for creature spells"
    );
}

/// The Infamous Cruelclaw: "Whenever The Infamous Cruelclaw deals combat
/// damage to a player, exile cards from the top of your library until you
/// exile a nonland card. You may cast that card by discarding a card rather
/// than paying its mana cost."
#[test]
fn the_infamous_cruelclaw_casts_the_exiled_card_by_discarding() {
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_INFAMOUS_CRUELCLAW])
        .hand(P0, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .build();
    let claw = s.find_on_battlefield(P0, &THE_INFAMOUS_CRUELCLAW).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = hit_unblocked(&s, claw);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let pay = Payment {
        alternative: Some(AlternativeCost::Offered),
        additional: vec![AdditionalCost::Discard(lions)],
        ..Payment::default()
    };
    let s = cast_from(&s, P0, bears, vec![], pay).unwrap();
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Casts `card` from P0's hand with the mana already in the pool and
/// resolves the spell (its enters trigger, if any, is then on the stack or
/// asks for targets).
fn cast_and_resolve(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

/// Seven cards in P0's graveyard: threshold (an ability word, 207.2c).
const SEVEN: [OracleId; 7] = [ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];

/// The first token (or other permanent) P0 controls with this name.
fn token_named(s: &GameState, name: &str) -> Option<ObjectId> {
    s.permanents()
        .find(|o| o.controller == P0 && o.card.name == name)
        .map(|o| o.id)
}

/// Whether the object has prowess (a triggered ability, 702.108a).
fn has_prowess(s: &GameState, id: ObjectId) -> bool {
    s.abilities_of(id).iter().any(|a| {
        matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Prowess")))
    })
}

/// Whether the object has the triggered ability with exactly this text
/// (ward, for instance).
fn has_trigger_text(s: &GameState, id: ObjectId, text: &str) -> bool {
    s.abilities_of(id)
        .iter()
        .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some(text)))
}

/// Whether P1's `blocker` may be declared as a blocker of `attacker`, from
/// the declare-blockers decision.
fn can_block_attacker(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// From the declare-attackers step: P0 attacks P1 with `attackers`, nobody
/// blocks, and the game runs to Kastral's choice of mode.
fn attack_to_kastral_mode(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(s, P0, attackers, P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    })
}

/// Resolves everything on the stack.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Kastral, the Windcrested: "Flying. Whenever one or more Birds you
/// control deal combat damage to a player, choose one — • You may put a
/// Bird creature card from your hand or graveyard onto the battlefield with
/// a finality counter on it. • Put a +1/+1 counter on each Bird you
/// control. • Draw a card."
#[test]
fn kastral_puts_a_bird_from_hand_or_graveyard_onto_the_battlefield() {
    for (hand, graveyard, bird) in [
        (&[PLUMECREED_ESCORT][..], &[][..], PLUMECREED_ESCORT),
        (&[][..], &[PLUMECREED_ESCORT][..], PLUMECREED_ESCORT),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KASTRAL_THE_WINDCRESTED])
            .hand(P0, hand)
            .graveyard(P0, graveyard)
            .build();
        let kastral = s.find_on_battlefield(P0, &KASTRAL_THE_WINDCRESTED).unwrap();
        let s = attack_to_kastral_mode(&s, &[kastral]);
        let s = option(&s, P0, 0);
        let s = resolve_top(&s);
        let id = match s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            }) => s
                .find_in_hand(P0, &bird)
                .or_else(|| s.find_in_graveyard(P0, &bird))
                .unwrap(),
            ref other => panic!("expected the choice of a Bird card, got {other:?}"),
        };
        let s = choose(&s, P0, vec![id]);
        let escort = s.find_on_battlefield(P0, &bird).unwrap();
        assert_eq!(
            s.object(escort).unwrap().counter(&CounterKind::finality()),
            1
        );
    }
}

#[test]
fn kastral_offers_only_bird_creature_cards() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KASTRAL_THE_WINDCRESTED])
        .hand(P0, &[BEAR_CUB])
        .graveyard(P0, &[PLUMECREED_ESCORT])
        .build();
    let kastral = s.find_on_battlefield(P0, &KASTRAL_THE_WINDCRESTED).unwrap();
    let s = attack_to_kastral_mode(&s, &[kastral]);
    let s = resolve_top(&option(&s, P0, 0));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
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
        "a Bear isn't a Bird"
    );
}

#[test]
fn kastral_counters_every_bird_or_draws() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KASTRAL_THE_WINDCRESTED, PLUMECREED_ESCORT, BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let kastral = s.find_on_battlefield(P0, &KASTRAL_THE_WINDCRESTED).unwrap();
    let escort = s.find_on_battlefield(P0, &PLUMECREED_ESCORT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hit = attack_to_kastral_mode(&s, &[kastral]);
    let counters = resolve_top(&option(&hit, P0, 1));
    assert_eq!(counters.power(kastral), Some(5));
    assert_eq!(counters.power(escort), Some(3));
    assert_eq!(counters.power(bear), Some(2), "not a Bird");
    let draw = resolve_top(&option(&hit, P0, 2));
    assert_eq!(draw.player(P0).hand.len(), 1);
}

/// "One or more Birds" trigger once for simultaneous damage, and any Bird
/// you control counts, not just Kastral.
#[test]
fn kastral_triggers_once_for_several_birds_and_for_any_bird() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KASTRAL_THE_WINDCRESTED, PLUMECREED_ESCORT])
        .unknown_library(P0, 3)
        .build();
    let kastral = s.find_on_battlefield(P0, &KASTRAL_THE_WINDCRESTED).unwrap();
    let escort = s.find_on_battlefield(P0, &PLUMECREED_ESCORT).unwrap();
    let both = attack(&s, P0, &[kastral, escort], P1);
    let both = advance_until(&both, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let both = option(&both, P0, 2);
    assert_eq!(both.stack.len(), 1, "one trigger for both Birds");
    let both = resolve_top(&both);
    assert_eq!(both.player(P0).hand.len(), 1);
    assert!(both.stack.is_empty());
    // Only the Escort attacks: Kastral stays home and the trigger still
    // happens.
    let alone = attack(&s, P0, &[escort], P1);
    let alone = advance_until(&alone, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    assert!(matches!(alone.pending, Some(Decision::TriggerMode { .. })));
}

/// Dreamdew Entrancer: "Reach. When this creature enters, tap up to one
/// target creature and put three stun counters on it. If you control that
/// creature, draw two cards."
#[test]
fn dreamdew_entrancer_stuns_a_creature_and_draws_if_you_control_it() {
    for (mine, draws) in [(false, 0), (true, 2)] {
        let s = Scenario::new()
            .hand(P0, &[DREAMDEW_ENTRANCER])
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let target = if mine {
            s.find_on_battlefield(P0, &BEAR_CUB).unwrap()
        } else {
            s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap()
        };
        let s = cast_and_resolve(&s, &DREAMDEW_ENTRANCER);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
        let o = s.object(target).unwrap();
        assert!(o.tapped);
        assert_eq!(o.counter(&CounterKind::Named("stun".into())), 3);
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

#[test]
fn dreamdew_entrancer_may_choose_no_target() {
    let s = Scenario::new()
        .hand(P0, &[DREAMDEW_ENTRANCER])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_and_resolve(&s, &DREAMDEW_ENTRANCER);
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Lilysplash Mentor: "Reach. {1}{G}{U}: Exile another target creature you
/// control, then return it to the battlefield under its owner's control
/// with a +1/+1 counter on it. Activate only as a sorcery."
#[test]
fn lilysplash_mentor_blinks_another_creature_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[LILYSPLASH_MENTOR, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mentor = s.find_on_battlefield(P0, &LILYSPLASH_MENTOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, mentor, "Exile another target");
    for illegal in [mentor, theirs] {
        assert!(
            activate(
                &s,
                P0,
                mentor,
                index,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mentor,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(back, bear);
    assert_eq!(s.power(back), Some(3));
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn lilysplash_mentor_is_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[LILYSPLASH_MENTOR, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mentor = s.find_on_battlefield(P0, &LILYSPLASH_MENTOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, mentor, "Exile another target");
    assert!(
        activate(
            &s,
            P0,
            mentor,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Ral, Crackling Wit: "Whenever you cast a noncreature spell, put a
/// loyalty counter on Ral. +1: Create a 1/1 blue and red Otter creature
/// token with prowess. −3: Draw three cards, then discard two cards. −10:
/// Draw three cards. You get an emblem with 'Instant and sorcery spells you
/// cast have storm.'"
#[test]
fn ral_gains_loyalty_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CRACKLING_WIT, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_CRACKLING_WIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(ral).unwrap().counter(&CounterKind::Loyalty), 4);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(ral).unwrap().counter(&CounterKind::Loyalty), 5);
}

#[test]
fn ral_plus_one_makes_an_otter() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CRACKLING_WIT])
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_CRACKLING_WIT).unwrap();
    let index = ability_index(&s, ral, "Create a 1/1 blue and red Otter");
    let s = resolve_top(&activate(&s, P0, ral, index, vec![], Payment::default()).unwrap());
    let otter = token_named(&s, "Otter Token").unwrap();
    assert!(has_prowess(&s, otter));
    assert_eq!(s.object(ral).unwrap().counter(&CounterKind::Loyalty), 5);
}

#[test]
fn ral_minus_three_draws_three_and_discards_two() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CRACKLING_WIT])
        .unknown_library(P0, 5)
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_CRACKLING_WIT).unwrap();
    let index = ability_index(&s, ral, "Draw three cards, then discard two");
    let s = resolve_top(&activate(&s, P0, ral, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.object(ral).unwrap().counter(&CounterKind::Loyalty), 1);
}

#[test]
fn ral_ultimate_gives_an_emblem_with_storm() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CRACKLING_WIT, BEAR_CUB])
        .counters(P0, &RAL_CRACKLING_WIT, CounterKind::Loyalty, 6)
        .hand(P0, &[GIANT_GROWTH, SHORE_UP])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ral = s.find_on_battlefield(P0, &RAL_CRACKLING_WIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, ral, "Draw three cards. You get an emblem");
    let s = resolve_top(&activate(&s, P0, ral, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 5);
    // Giant Growth is the first spell: storm copies nothing. Shore Up is the
    // second: one copy.
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &SHORE_UP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let mut s = s;
    let mut guard = 0;
    while (!s.stack.is_empty() || s.pending.is_some()) && guard < 20 {
        guard += 1;
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                player,
                ..
            }) => choose_targets(&s, player, vec![Target::Object(bear)]),
            Some(Decision::TriggerTargets { player, .. }) => {
                choose_targets(&s, player, vec![Target::Object(bear)])
            }
            Some(other) => panic!("unexpected decision {other:?}"),
            None => resolve_top(&s),
        };
    }
    // 2 base +3 (Giant Growth) +1 +1 (Shore Up and its storm copy).
    assert_eq!(s.power(bear), Some(7));
}

/// Bria, Riptide Rogue: "Prowess. Other creatures you control have
/// prowess. Whenever you cast a noncreature spell, target creature you
/// control can't be blocked this turn."
#[test]
fn bria_grants_prowess_and_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIA_RIPTIDE_ROGUE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHORE_UP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bria = s.find_on_battlefield(P0, &BRIA_RIPTIDE_ROGUE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(has_prowess(&s, bria));
    assert!(has_prowess(&s, bear), "other creatures have prowess");
    let s = cast(
        &s,
        P0,
        &SHORE_UP,
        vec![Target::Object(bria)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_all(&s);
    assert_eq!(s.power(bear), Some(3), "prowess from Bria's grant");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert!(!can_block_attacker(&s, angel, bear), "can't be blocked");
}

/// Stormcatch Mentor: "Haste. Prowess. Instant and sorcery spells you cast
/// cost {1} less to cast."
#[test]
fn stormcatch_mentor_discounts_instants_and_sorceries_only() {
    let build = |with_mentor: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[PEARL_OF_WISDOM, BEAR_CUB])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 1);
        if with_mentor {
            sc = sc.battlefield(P0, &[STORMCATCH_MENTOR]);
        }
        sc.build()
    };
    assert!(
        try_cast(
            &build(false),
            P0,
            &PEARL_OF_WISDOM,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(true);
    let mentor = s.find_on_battlefield(P0, &STORMCATCH_MENTOR).unwrap();
    let s = cast(&s, P0, &PEARL_OF_WISDOM, vec![], Payment::from_pool());
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "Bear Cub and two cards drawn");
    assert!(s.object(mentor).is_some());
    // A creature spell isn't discounted.
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[STORMCATCH_MENTOR])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

/// Tidecaller Mentor: "Menace. Threshold — When this creature enters, if
/// there are seven or more cards in your graveyard, return up to one target
/// nonland permanent to its owner's hand."
#[test]
fn tidecaller_mentor_bounces_a_nonland_permanent_with_threshold() {
    let s = Scenario::new()
        .hand(P0, &[TIDECALLER_MENTOR])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .graveyard(P0, &SEVEN)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast_and_resolve(&s, &TIDECALLER_MENTOR);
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
        "a land isn't a legal target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

#[test]
fn tidecaller_mentor_does_nothing_below_threshold() {
    let s = Scenario::new()
        .hand(P0, &[TIDECALLER_MENTOR])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &SEVEN[..6])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_and_resolve(&s, &TIDECALLER_MENTOR);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty(), "an intervening if: no trigger");
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Mind Drill Assailant: "Threshold — As long as there are seven or more
/// cards in your graveyard, this creature gets +3/+0. {2}{U/B}: Surveil 1."
#[test]
fn mind_drill_assailant_gets_three_power_with_threshold() {
    for (graveyard, power) in [(&SEVEN[..6], 2), (&SEVEN[..], 5)] {
        let s = Scenario::new()
            .battlefield(P0, &[MIND_DRILL_ASSAILANT])
            .graveyard(P0, graveyard)
            .build();
        let assailant = s.find_on_battlefield(P0, &MIND_DRILL_ASSAILANT).unwrap();
        assert_eq!(s.power(assailant), Some(power));
        assert_eq!(s.toughness(assailant), Some(5));
    }
}

#[test]
fn mind_drill_assailant_surveils_for_two_and_a_hybrid_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_DRILL_ASSAILANT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let assailant = s.find_on_battlefield(P0, &MIND_DRILL_ASSAILANT).unwrap();
    let index = ability_index(&s, assailant, "Surveil 1");
    let s = resolve_top(&activate(&s, P0, assailant, index, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Vren, the Relentless: "Ward {2}. If a creature an opponent controls
/// would die, exile it instead. At the beginning of each end step, create X
/// 1/1 black Rat creature tokens with 'This token gets +1/+1 for each other
/// Rat you control,' where X is the number of creatures that were exiled
/// under your opponents' control this turn."
#[test]
fn vren_has_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[VREN_THE_RELENTLESS])
        .build();
    let vren = s.find_on_battlefield(P0, &VREN_THE_RELENTLESS).unwrap();
    assert!(has_trigger_text(&s, vren, "Ward {2}"));
}

/// Vren: if Vren leaves the battlefield at the same time as opposing
/// creatures die, they're still exiled (the card's ruling; 614.1 with
/// 701.8a: the destruction is one event, its replacements judged before
/// anything moves).
#[test]
fn vren_exiles_creatures_destroyed_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[VREN_THE_RELENTLESS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &VREN_THE_RELENTLESS).is_some());
    assert!(
        s.find_in_graveyard(P1, &BEAR_CUB).is_none(),
        "exiled instead"
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).is_some_and(|o| o.owner == P1))
    );
}

#[test]
fn vren_exiles_dying_opposing_creatures_and_makes_rats_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VREN_THE_RELENTLESS, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none(), "not died");
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| s.object(**id).is_some_and(|o| o.owner == P1))
            .count(),
        1
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let rat = token_named(&s, "Rat Token").unwrap();
    // 1/1, +1/+1 for Vren (a Rat too).
    assert_eq!(s.power(rat), Some(2));
    assert_eq!(s.toughness(rat), Some(2));
}

#[test]
fn vren_leaves_your_own_creatures_alone_and_makes_no_rat_without_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[VREN_THE_RELENTLESS, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &BEAR_CUB).is_some(),
        "your own dies"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(token_named(&s, "Rat Token").is_none());
}

#[test]
fn vren_makes_rats_at_an_opponents_end_step_too() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VREN_THE_RELENTLESS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert!(token_named(&s, "Rat Token").is_some());
}

/// Seedpod Squire: "Whenever this creature attacks, target creature you
/// control without flying gets +1/+1 until end of turn."
#[test]
fn seedpod_squire_pumps_a_creature_without_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEEDPOD_SQUIRE, BEAR_CUB, SERRA_ANGEL])
        .build();
    let squire = s.find_on_battlefield(P0, &SEEDPOD_SQUIRE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P0, &[squire], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A creature with flying (the Squire itself included) is not a legal
    // target.
    for illegal in [angel, squire] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
}

/// Plumecreed Mentor: "Whenever this creature or another creature you
/// control with flying enters, put a +1/+1 counter on target creature you
/// control without flying."
#[test]
fn plumecreed_mentor_counters_when_itself_or_a_flier_enters() {
    // Itself.
    let s = Scenario::new()
        .hand(P0, &[PLUMECREED_MENTOR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_and_resolve(&s, &PLUMECREED_MENTOR);
    let mentor = s.find_on_battlefield(P0, &PLUMECREED_MENTOR).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mentor)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature with flying isn't a legal target"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    // Another creature with flying entering.
    let s = Scenario::new()
        .hand(P0, &[SERRA_ANGEL])
        .battlefield(P0, &[PLUMECREED_MENTOR, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_and_resolve(&s, &SERRA_ANGEL);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    // A creature without flying entering doesn't trigger it.
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .battlefield(P0, &[PLUMECREED_MENTOR])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_and_resolve(&s, &BEAR_CUB);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

/// Pond Prophet: "When this creature enters, draw a card." Its hybrid
/// {G/U}{G/U} cost is payable with blue mana alone.
#[test]
fn pond_prophet_draws_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[POND_PROPHET])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast_and_resolve(&s, &POND_PROPHET);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &POND_PROPHET).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Tempest Angler: "Whenever you cast a noncreature spell, put a +1/+1
/// counter on this creature."
#[test]
fn tempest_angler_grows_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPEST_ANGLER])
        .hand(P0, &[GIANT_GROWTH, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angler = s.find_on_battlefield(P0, &TEMPEST_ANGLER).unwrap();
    // A creature spell doesn't trigger it.
    let s2 = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s2.stack.len(), 1);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(angler)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "spell and trigger");
    let s = resolve_top(&s);
    assert_eq!(
        s.power(angler),
        Some(3),
        "the counter, before Giant Growth resolves"
    );
}

// ---------------------------------------------------------------------------
// ----- The multicolour cards -----

fn token_card(name: &str, subtype: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature_token(name, &[Color::Green], &[subtype], power, toughness)
}

fn test_creature(name: &str, subtypes: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{0}", subtypes, power, toughness)
}

fn mana_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .expect("a mana ability")
}

/// Burrowguard Mentor: "Trample. Burrowguard Mentor's power and toughness
/// are each equal to the number of creatures you control."
#[test]
fn burrowguard_mentor_counts_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BURROWGUARD_MENTOR, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let mentor = s.find_on_battlefield(P0, &BURROWGUARD_MENTOR).unwrap();
    assert!(s.has_keyword(mentor, Keyword::Trample));
    assert_eq!(s.power(mentor), Some(3));
    assert_eq!(s.toughness(mentor), Some(3));
    let alone = Scenario::new()
        .battlefield(P0, &[BURROWGUARD_MENTOR])
        .build();
    let mentor = alone.find_on_battlefield(P0, &BURROWGUARD_MENTOR).unwrap();
    assert_eq!(alone.power(mentor), Some(1), "itself");
}

/// Finneas, Ace Archer: "Reach, vigilance. Whenever Finneas attacks, put a
/// +1/+1 counter on each other creature you control that's a token or a
/// Rabbit. Then if creatures you control have total power 10 or greater,
/// draw a card."
#[test]
fn finneas_counters_tokens_and_rabbits_and_draws_at_ten_power() {
    let setup = |extra: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FINNEAS_ACE_ARCHER, BEAR_CUB])
            .battlefield(P0, extra)
            .permanent(P0, token_card("Test Token", "Squirrel Token", 1, 1))
            .permanent(P0, test_creature("Test Rabbit", &["Rabbit"], 1, 1))
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, FOREST])
            .build()
    };
    let s = setup(&[]);
    let finneas = s.find_on_battlefield(P0, &FINNEAS_ACE_ARCHER).unwrap();
    for k in [Keyword::Reach, Keyword::Vigilance] {
        assert!(s.has_keyword(finneas, k));
    }
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let token = s.find_on_battlefield_named(P0, "Test Token").unwrap();
    let rabbit = s.find_on_battlefield_named(P0, "Test Rabbit").unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&attack(&s, P0, &[finneas], P1));
    assert_eq!(s.power(token), Some(2));
    assert_eq!(s.power(rabbit), Some(2));
    assert_eq!(s.power(cub), Some(2), "neither a token nor a Rabbit");
    assert_eq!(s.power(finneas), Some(2), "other creatures only");
    assert_eq!(s.player(P0).hand.len(), hand, "total power 8");
    // With a Serra Angel the total is 12.
    let s = setup(&[SERRA_ANGEL]);
    let finneas = s.find_on_battlefield(P0, &FINNEAS_ACE_ARCHER).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&attack(&s, P0, &[finneas], P1));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Head of the Homestead: "When this creature enters, create two 1/1 white
/// Rabbit creature tokens."
#[test]
fn head_of_the_homestead_makes_two_rabbits() {
    let s = Scenario::new()
        .hand(P0, &[HEAD_OF_THE_HOMESTEAD])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &HEAD_OF_THE_HOMESTEAD,
        vec![],
        Payment::from_pool(),
    ));
    let rabbits = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Rabbit Token" && o.card.is_token)
        .count();
    assert_eq!(rabbits, 2);
}

/// Byrke, Long Ear of the Law: "Vigilance. When Byrke enters, put a +1/+1
/// counter on each of up to two target creatures."
#[test]
fn byrke_puts_counters_on_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BYRKE_LONG_EAR_OF_THE_LAW])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BYRKE_LONG_EAR_OF_THE_LAW,
        vec![],
        Payment::from_pool(),
    ));
    let byrke = s
        .find_on_battlefield(P0, &BYRKE_LONG_EAR_OF_THE_LAW)
        .unwrap();
    assert!(s.has_keyword(byrke, Keyword::Vigilance));
    let three = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![
                Target::Object(cub),
                Target::Object(bears),
                Target::Object(angel),
            ],
        },
        &ApplyFlags::NONE,
    );
    assert!(three.is_err(), "up to two");
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(cub), Target::Object(bears)],
    ));
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(angel), Some(4));
}

/// Byrke: "Whenever a creature you control with a +1/+1 counter on it
/// attacks, double the number of +1/+1 counters on it."
#[test]
fn byrke_doubles_counters_on_attacking_creatures_that_have_them() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BYRKE_LONG_EAR_OF_THE_LAW, BEAR_CUB, GRIZZLY_BEARS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let byrke = s
        .find_on_battlefield(P0, &BYRKE_LONG_EAR_OF_THE_LAW)
        .unwrap();
    let s = attack(&s, P0, &[cub, bears, byrke], P1);
    assert_eq!(s.stack.len(), 1, "only the creature with counters");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert_eq!(s.power(cub), Some(6));
    assert_eq!(s.power(bears), Some(2));
}

/// Baylen, the Haymaker: "Tap two untapped tokens you control: Add one mana
/// of any color. Tap three untapped tokens you control: Draw a card. Tap
/// four untapped tokens you control: Put three +1/+1 counters on Baylen. It
/// gains trample until end of turn."
#[test]
fn baylen_taps_tokens_for_mana_cards_and_counters() {
    let tokens = |n: usize| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[BAYLEN_THE_HAYMAKER, BEAR_CUB])
            .library(P0, &[FOREST, FOREST]);
        for _ in 0..n {
            sc = sc.permanent(P0, token_card("Test Token", "Rabbit Token", 1, 1));
        }
        sc.build()
    };
    let token_ids = |s: &GameState| -> Vec<ObjectId> {
        s.permanents_controlled_by(P0)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.is_token)
            .collect()
    };
    let tap = |ids: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::default()
    };
    let s = tokens(4);
    let baylen = s.find_on_battlefield(P0, &BAYLEN_THE_HAYMAKER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let t = token_ids(&s);
    // Two tokens: one mana of any color.
    let mana = mana_index(&s, baylen);
    assert!(activate_for_mana(&s, P0, baylen, mana, tap(&t[..1]), ManaType::Red).is_err());
    assert!(
        activate_for_mana(&s, P0, baylen, mana, tap(&[t[0], cub]), ManaType::Red).is_err(),
        "a token"
    );
    let red = activate_for_mana(&s, P0, baylen, mana, tap(&t[..2]), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(red.object(t[0]).unwrap().tapped && red.object(t[1]).unwrap().tapped);
    // Three tokens: draw a card.
    let draw = ability_index(&s, baylen, "Draw a card");
    let hand = s.player(P0).hand.len();
    let drawn = resolve_top(&activate(&s, P0, baylen, draw, vec![], tap(&t[..3])).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), hand + 1);
    // Four tokens: three counters and trample.
    let grow = ability_index(&s, baylen, "three +1/+1 counters");
    let grown = resolve_top(&activate(&s, P0, baylen, grow, vec![], tap(&t)).unwrap());
    assert_eq!(grown.power(baylen), Some(7));
    assert_eq!(grown.toughness(baylen), Some(6));
    assert!(grown.has_keyword(baylen, Keyword::Trample));
    // Only three tokens: not enough for the counters.
    let three = tokens(3);
    let baylen = three.find_on_battlefield(P0, &BAYLEN_THE_HAYMAKER).unwrap();
    let t = token_ids(&three);
    assert!(activate(&three, P0, baylen, grow, vec![], tap(&t)).is_err());
}

/// Helga, Skittish Seer: "Whenever you cast a creature spell with mana
/// value 4 or greater, you draw a card, gain 1 life, and put a +1/+1
/// counter on Helga."
#[test]
fn helga_rewards_big_creature_spells() {
    let creature = |name: &str, cost: &str| {
        CardDefinition::creature(OracleId::new(name), name, cost, &["Bear"], 2, 2)
    };
    let s = Scenario::new()
        .battlefield(P0, &[HELGA_SKITTISH_SEER])
        .card_in_hand(P0, creature("Big Bear", "{4}"))
        .card_in_hand(P0, creature("Small Bear", "{3}"))
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("Big Trick"), "Big Trick", "{4}")
                .spell(vec![], Effect::Sequence(vec![])),
        )
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 11)
        .build();
    let helga = s.find_on_battlefield(P0, &HELGA_SKITTISH_SEER).unwrap();
    let cast_named = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap()
    };
    let small = cast_named(&s, "Small Bear");
    assert_eq!(small.stack.len(), 1, "mana value 3");
    let trick = cast_named(&s, "Big Trick");
    assert_eq!(trick.stack.len(), 1, "not a creature spell");
    let hand = s.player(P0).hand.len();
    let life = s.player(P0).life;
    let big = cast_named(&s, "Big Bear");
    assert_eq!(big.stack.len(), 2);
    let big = resolve_top(&big);
    assert_eq!(
        big.player(P0).hand.len(),
        hand - 1 + 1,
        "cast one, drew one"
    );
    assert_eq!(big.player(P0).life, life + 1);
    assert_eq!(big.power(helga), Some(2));
}

/// Helga, Skittish Seer: "{T}: Add X mana of any one color, where X is
/// Helga's power. Spend this mana only to cast creature spells with mana
/// value 4 or greater or creature spells with {X} in their mana costs."
#[test]
fn helga_mana_is_restricted_to_big_or_x_creature_spells() {
    let creature = |name: &str, cost: &str| {
        CardDefinition::creature(OracleId::new(name), name, cost, &["Bear"], 2, 2)
    };
    let s = Scenario::new()
        .battlefield(P0, &[HELGA_SKITTISH_SEER])
        .counters(P0, &HELGA_SKITTISH_SEER, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(P0, creature("Big Bear", "{4}"))
        .card_in_hand(P0, creature("Small Bear", "{2}"))
        .card_in_hand(P0, creature("X Bear", "{X}"))
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("Cheap Trick"), "Cheap Trick", "{2}")
                .spell(vec![], Effect::Sequence(vec![])),
        )
        .build();
    let helga = s.find_on_battlefield(P0, &HELGA_SKITTISH_SEER).unwrap();
    let mana = mana_index(&s, helga);
    let s = activate_for_mana(&s, P0, helga, mana, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.get(ManaType::Blue),
        2,
        "Helga's power"
    );
    let attempt = |name: &str, x: u32| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attempt("Small Bear", 0).is_err(), "mana value 2");
    assert!(attempt("Cheap Trick", 0).is_err(), "not a creature spell");
    assert!(attempt("X Bear", 2).is_ok(), "{{X}} in its mana cost");
    let mut with_green = s.clone();
    with_green.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let card = with_green.find_in_hand_named(P0, "Big Bear").unwrap();
    assert!(
        cast_from(&with_green, P0, card, vec![], Payment::from_pool()).is_ok(),
        "mana value 4"
    );
}

// Black multicolour cards

/// Cindering Cutthroat: "This creature enters with a +1/+1 counter on it if
/// an opponent lost life this turn." Both branches.
#[test]
fn cindering_cutthroat_enters_with_a_counter_if_an_opponent_lost_life() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, CINDERING_CUTTHROAT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let plain = cast_and_resolve(&s, &CINDERING_CUTTHROAT);
    let cutthroat = plain.find_on_battlefield(P0, &CINDERING_CUTTHROAT).unwrap();
    assert_eq!(
        (plain.power(cutthroat), plain.toughness(cutthroat)),
        (Some(3), Some(2))
    );
    let hit = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let hit = cast_and_resolve(&hit, &CINDERING_CUTTHROAT);
    let cutthroat = hit.find_on_battlefield(P0, &CINDERING_CUTTHROAT).unwrap();
    assert_eq!(
        (hit.power(cutthroat), hit.toughness(cutthroat)),
        (Some(4), Some(3))
    );
}

/// Cindering Cutthroat: "{1}{B/R}: This creature gains menace until end of
/// turn."
#[test]
fn cindering_cutthroat_gains_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDERING_CUTTHROAT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cutthroat = s.find_on_battlefield(P0, &CINDERING_CUTTHROAT).unwrap();
    assert!(!s.has_keyword(cutthroat, Keyword::Menace));
    let i = ability_index(&s, cutthroat, "gains menace");
    let s = resolve_top(&activate(&s, P0, cutthroat, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(cutthroat, Keyword::Menace));
}

/// Fireglass Mentor: "At the beginning of your second main phase, if an
/// opponent lost life this turn, exile the top two cards of your library.
/// Choose one of them. Until end of turn, you may play that card."
#[test]
fn fireglass_mentor_exiles_two_and_lets_you_play_one() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREGLASS_MENTOR])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let forest = exiled(&s, &FOREST);
    let bear = exiled(&s, &BEAR_CUB);
    let s = choose(&s, P0, vec![forest]);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, bear).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the chosen card"
    );
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Fireglass Mentor: no trigger if no opponent lost life.
#[test]
fn fireglass_mentor_needs_an_opponent_to_have_lost_life() {
    let s = Scenario::new()
        .step(Step::EndOfCombat)
        .battlefield(P0, &[FIREGLASS_MENTOR])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Gev, Scaled Scorch: "Ward—Pay 2 life."
#[test]
fn gev_has_ward_pay_two_life() {
    for (pays, dies) in [(false, false), (true, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GEV_SCALED_SCORCH])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .build();
        let gev = s.find_on_battlefield(P0, &GEV_SCALED_SCORCH).unwrap();
        let s = resolve_top(&cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(gev)],
            Payment::from_pool(),
        ));
        let s = pay(&s, P1, pays.then(Payment::default));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(
            s.find_on_battlefield(P0, &GEV_SCALED_SCORCH).is_none(),
            dies,
            "pays: {pays}"
        );
        assert_eq!(s.player(P1).life, if pays { 18 } else { 20 });
    }
}

/// Gev: creatures entering at the same time as Gev don't get its counters
/// (the card's ruling; 614.12: only replacement effects of permanents
/// already there, and the entering one's own, apply).
#[test]
fn gev_gives_no_counter_to_creatures_entering_with_it() {
    let raise = CardDefinition::sorcery(OracleId::new("Raise"), "Raise", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Creature]),
            ),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    );
    let s = Scenario::new()
        .graveyard(P0, &[GEV_SCALED_SCORCH, BEAR_CUB])
        .card_in_hand(P0, raise)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let card = s.find_in_hand_named(P0, "Raise").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.find_on_battlefield(P0, &GEV_SCALED_SCORCH).is_some());
    assert_eq!(s.power(cub), Some(2), "no counter");
}

/// Gev: "Other creatures you control enter with an additional +1/+1 counter
/// on them for each opponent who lost life this turn."
#[test]
fn gev_adds_a_counter_for_an_opponent_who_lost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GEV_SCALED_SCORCH])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let plain = cast_and_resolve(&s, &GRIZZLY_BEARS);
    let bears = plain.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plain.power(bears), Some(2), "no opponent lost life");
    let hit = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let hit = cast_and_resolve(&hit, &GRIZZLY_BEARS);
    let bears = hit.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(hit.power(bears), Some(3));
    // Gev itself, and creatures the opponent controls, don't get it.
    let gev = hit.find_on_battlefield(P0, &GEV_SCALED_SCORCH).unwrap();
    assert_eq!(hit.power(gev), Some(3));
}

/// Gev: "Whenever you cast a Lizard spell, Gev deals 1 damage to target
/// opponent." A non-Lizard doesn't trigger it.
#[test]
fn gev_pings_when_you_cast_a_lizard() {
    let s = Scenario::new()
        .battlefield(P0, &[GEV_SCALED_SCORCH])
        .hand(P0, &[AGATE_BLADE_ASSASSIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(bears.stack.len() == 1, "just the spell");
    let s = cast(&s, P0, &AGATE_BLADE_ASSASSIN, vec![], Payment::from_pool());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Glarb, Calamity's Augur: "You may play lands and cast spells with mana
/// value 4 or greater from the top of your library."
#[test]
fn glarb_plays_lands_and_casts_big_spells_from_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[GLARB_CALAMITYS_AUGUR])
        .library(P0, &[FOREST, SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let top = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, top).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // The Serra Angel (mana value 5) is now on top.
    let angel = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // The Bear Cub (mana value 2) can't be cast from the top.
    let cub = s.player(P0).library[0];
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
}

/// Glarb: an {X} spell on top may be cast with an X that makes its mana
/// value 4 or greater (the card's ruling; 601.3b, 202.3e): Blaze
/// ({X}{R}) with X = 3, not with X = 2.
#[test]
fn glarb_casts_an_x_spell_with_a_big_enough_x() {
    let s = Scenario::new()
        .battlefield(P0, &[GLARB_CALAMITYS_AUGUR])
        .library(P0, &[BLAZE, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let fireball = s.player(P0).library[0];
    let with_x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, fireball)
                .targets(vec![Target::Player(P1)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(2).is_err(), "mana value 3");
    assert!(
        queries::can_cast(&s, fireball, false, None),
        "offered for the X that lets it"
    );
    let s = resolve_top(&with_x(3).expect("mana value 4"));
    assert_eq!(s.player(P1).life, 17);
}

/// Glarb: "{T}: Surveil 2." and deathtouch.
#[test]
fn glarb_surveils_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GLARB_CALAMITYS_AUGUR])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB])
        .build();
    let glarb = s.find_on_battlefield(P0, &GLARB_CALAMITYS_AUGUR).unwrap();
    assert!(s.has_keyword(glarb, Keyword::Deathtouch));
    let i = ability_index(&s, glarb, "Surveil 2");
    let s = resolve_top(&activate(&s, P0, glarb, i, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Lunar Convocation: "At the beginning of your end step, if you gained life
/// this turn, each opponent loses 1 life." Gaining but not losing life: no
/// Bat.
#[test]
fn lunar_convocation_drains_after_gaining_life() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[LUNAR_CONVOCATION])
        .hand(P0, &[HEALING_SALVE])
        .mana(P0, ManaType::White, 1)
        .build();
    let quiet = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(quiet.stack.is_empty(), "no life gained");
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "only the drain trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(token_named(&s, "Bat Token").is_none());
}

/// Lunar Convocation: "{1}{B}, Pay 2 life: Draw a card." Gaining and losing
/// life this turn makes the second trigger create a Bat as well.
#[test]
fn lunar_convocation_makes_a_bat_after_gaining_and_losing_life() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[LUNAR_CONVOCATION])
        .hand(P0, &[HEALING_SALVE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 3)
        .build();
    let lunar = s.find_on_battlefield(P0, &LUNAR_CONVOCATION).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    let i = ability_index(&s, lunar, "Draw a card");
    let s = resolve_top(&activate(&s, P0, lunar, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 21);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 19);
    let bat = token_named(&s, "Bat Token").expect("a Bat token");
    assert!(s.has_keyword(bat, Keyword::Flying));
}

/// Moonrise Cleric: "Flying. Whenever this creature attacks, you gain 1
/// life." Its hybrid cost can be paid with white or black mana.
#[test]
fn moonrise_cleric_gains_life_when_attacking() {
    for color in [ManaType::White, ManaType::Black] {
        let s = Scenario::new()
            .hand(P0, &[MOONRISE_CLERIC])
            .mana(P0, color, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        assert!(try_cast(&s, P0, &MOONRISE_CLERIC, vec![], Payment::from_pool()).is_ok());
    }
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MOONRISE_CLERIC])
        .build();
    let cleric = s.find_on_battlefield(P0, &MOONRISE_CLERIC).unwrap();
    assert!(s.has_keyword(cleric, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[cleric], P1));
    assert_eq!(s.player(P0).life, 21);
}

/// Starseer Mentor: "At the beginning of your end step, if you gained or
/// lost life this turn, target opponent loses 3 life unless they sacrifice a
/// nonland permanent of their choice or discard a card." Declining loses 3;
/// discarding or sacrificing pays; no life change: no trigger.
#[test]
fn starseer_mentor_punishes_the_opponent_after_a_life_change() {
    let build = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[STARSEER_MENTOR])
            .battlefield(P1, &[BEAR_CUB, ISLAND])
            .hand(P0, &[HEALING_SALVE])
            .hand(P1, &[SWAMP])
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let start = |s: &GameState| {
        let s = resolve_top(&cast_mode(
            s,
            P0,
            &HEALING_SALVE,
            vec![Target::Player(P0)],
            Payment::from_pool(),
            Some(0),
        ));
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End
                && (!s.stack.is_empty()
                    || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
        });
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        resolve_top(&s)
    };
    let quiet = advance_until(&build(), |s| {
        s.turn.step == Step::End && s.priority.is_some()
    });
    assert!(quiet.stack.is_empty());
    // Decline.
    let s = start(&build());
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = choose(&s, P1, vec![]);
    assert_eq!(s.player(P1).life, 17);
    // Discard a card.
    let s = start(&build());
    let swamp = s.find_in_hand(P1, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![swamp]);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    // Sacrifice a nonland permanent (lands aren't allowed).
    let s = start(&build());
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land"
    );
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![cub]);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Vinereap Mentor: "When this creature enters or dies, create a Food
/// token."
#[test]
fn vinereap_mentor_makes_a_food_when_it_enters_and_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[VINEREAP_MENTOR, MURDER])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_and_resolve(&s, &VINEREAP_MENTOR);
    let s = resolve_top(&s);
    assert!(token_named(&s, "Food Token").is_some());
    let mentor = s.find_on_battlefield(P0, &VINEREAP_MENTOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(mentor)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let foods = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Food Token")
        .count();
    assert_eq!(foods, 2);
}

/// Ygra, Eater of All: "Other creatures are Food artifacts in addition to
/// their other types and have '{2}, {T}, Sacrifice this permanent: You gain
/// 3 life.' Whenever a Food is put into a graveyard from the battlefield,
/// put two +1/+1 counters on Ygra."
#[test]
fn ygra_makes_other_creatures_food_and_grows_when_they_are_eaten() {
    let s = Scenario::new()
        .battlefield(P0, &[YGRA_EATER_OF_ALL, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ygra = s.find_on_battlefield(P0, &YGRA_EATER_OF_ALL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let foods = s.objects_matching(&ObjectFilter::permanent().subtype("Food"), P0, None);
    assert!(foods.contains(&cub) && foods.contains(&theirs));
    assert!(!foods.contains(&ygra), "Ygra isn't Food");
    let artifacts = s.objects_matching(
        &ObjectFilter::permanent().with_type(CardType::Artifact),
        P0,
        None,
    );
    assert!(artifacts.contains(&cub));
    let i = ability_index(&s, cub, "Sacrifice this permanent");
    let s = activate(&s, P0, cub, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(
        s.object(ygra)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Ygra: a real Food token (an opponent's too) going to the graveyard also
/// grows it, and a creature dying is a Food going to the graveyard.
#[test]
fn ygra_grows_when_any_food_leaves_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[YGRA_EATER_OF_ALL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ygra = s.find_on_battlefield(P0, &YGRA_EATER_OF_ALL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(
        s.object(ygra)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2,
        "the dead creature was a Food"
    );
}

/// Ygra: "Ward—Sacrifice a Food." An opponent must sacrifice a Food or the
/// spell is countered.
#[test]
fn ygra_has_ward_sacrifice_a_food() {
    for (pays, dies) in [(false, false), (true, true)] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[YGRA_EATER_OF_ALL])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P1, &[MURDER])
            .mana(P1, ManaType::Black, 3)
            .build();
        let ygra = s.find_on_battlefield(P0, &YGRA_EATER_OF_ALL).unwrap();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(ygra)],
            Payment::from_pool(),
        ));
        assert!(
            matches!(s.pending, Some(Decision::EffectChoice { .. })),
            "{:?} stack {}",
            s.pending,
            s.stack.len()
        );
        let mut s = choose(&s, P1, if pays { vec![cub] } else { vec![] });
        // The sacrificed Food also triggers Ygra, above Murder.
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert_eq!(
            s.find_on_battlefield(P0, &YGRA_EATER_OF_ALL).is_none(),
            dies,
            "pays: {pays}"
        );
    }
}

/// Zoraline, Cosmos Caller: "Whenever a Bat you control attacks, you gain 1
/// life." Each attacking Bat triggers it; a non-Bat doesn't.
#[test]
fn zoraline_gains_life_for_each_attacking_bat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZORALINE_COSMOS_CALLER, MOONRISE_CLERIC, BEAR_CUB])
        .build();
    let ids: Vec<_> = [&MOONRISE_CLERIC, &BEAR_CUB]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let mut s = attack(&s, P0, &ids, P1);
    // Moonrise Cleric's own trigger, Zoraline's for it, and Zoraline's
    // attack ability isn't there (Zoraline isn't attacking).
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 22);
}

/// Zoraline: "Whenever Zoraline enters or attacks, you may pay {W}{B} and 2
/// life. When you do, return target nonland permanent card with mana value 3
/// or less from your graveyard to the battlefield with a finality counter on
/// it."
#[test]
fn zoraline_returns_a_cheap_permanent_when_it_enters() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ZORALINE_COSMOS_CALLER])
            .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, ISLAND])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = cast_and_resolve(&build(), &ZORALINE_COSMOS_CALLER);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    for bad in [angel, island] {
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
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(back).unwrap().counter(&CounterKind::finality()), 1);
    assert_eq!(s.player(P0).life, 18);
    // Declining pays nothing.
    let s = cast_and_resolve(&build(), &ZORALINE_COSMOS_CALLER);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Zoraline's attack trigger offers the same payment.
#[test]
fn zoraline_returns_a_permanent_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZORALINE_COSMOS_CALLER])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let zoraline = s.find_on_battlefield(P0, &ZORALINE_COSMOS_CALLER).unwrap();
    let mut s = attack(&s, P0, &[zoraline], P1);
    // Her Bat trigger first or second: resolve until the payment is asked.
    while !matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ) {
        s = resolve_top(&s);
    }
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Expend cards ---------------------------------------------------------

fn costing(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, cost).spell(vec![], Effect::Sequence(vec![]))
}

fn cast_named(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap()
}

/// Junkblade Bruiser: "Whenever you expend 4, this creature gets +2/+1
/// until end of turn."
#[test]
fn junkblade_bruiser_grows_on_expend_4() {
    let s = Scenario::new()
        .battlefield(P0, &[JUNKBLADE_BRUISER])
        .card_in_hand(P0, costing("Four", "{4}"))
        .mana(P0, ManaType::Red, 4)
        .build();
    let bruiser = s.find_on_battlefield(P0, &JUNKBLADE_BRUISER).unwrap();
    assert_eq!((s.power(bruiser), s.toughness(bruiser)), (Some(4), Some(5)));
    let s = cast_named(&s, "Four");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(bruiser), s.toughness(bruiser)), (Some(6), Some(6)));
    assert!(s.has_keyword(bruiser, Keyword::Trample));
}

#[test]
fn junkblade_bruiser_does_not_grow_below_four() {
    let s = Scenario::new()
        .battlefield(P0, &[JUNKBLADE_BRUISER])
        .card_in_hand(P0, costing("Three", "{3}"))
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_named(&s, "Three");
    assert_eq!(s.stack.len(), 1);
}

/// Wandertale Mentor: "Whenever you expend 4, put a +1/+1 counter on this
/// creature. {T}: Add {R} or {G}."
#[test]
fn wandertale_mentor_gets_a_counter_on_expend_4() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERTALE_MENTOR])
        .card_in_hand(P0, costing("Four", "{4}"))
        .mana(P0, ManaType::Red, 4)
        .build();
    let mentor = s.find_on_battlefield(P0, &WANDERTALE_MENTOR).unwrap();
    let s = cast_named(&s, "Four");
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(mentor), Some(3));
    assert_eq!(
        s.object(mentor)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn wandertale_mentor_does_not_grow_below_four() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERTALE_MENTOR])
        .card_in_hand(P0, costing("Three", "{3}"))
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_named(&s, "Three");
    assert_eq!(s.stack.len(), 1);
}

/// Muerra, Trash Tactician: "At the beginning of your first main phase, add
/// {R} or {G} for each Raccoon you control."
#[test]
fn muerra_adds_mana_for_each_raccoon_at_your_first_main_phase() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[MUERRA_TRASH_TACTICIAN, WANDERTALE_MENTOR, BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && (s.pending.is_some() || !s.stack.is_empty())
    });
    let mut s = s;
    while s.pending.is_some() || !s.stack.is_empty() {
        if s.pending.is_some() {
            s = option(&s, P0, 0);
        } else {
            s = resolve_top(&s);
        }
    }
    // Muerra and the Mentor are Raccoons; the Bear isn't.
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Muerra: "Whenever you expend 4, you gain 3 life." and "Whenever you
/// expend 8, exile the top two cards of your library. Until the end of your
/// next turn, you may play those cards."
#[test]
fn muerra_gains_life_at_4_and_exiles_two_at_8() {
    let s = Scenario::new()
        .battlefield(P0, &[MUERRA_TRASH_TACTICIAN])
        .card_in_hand(P0, costing("Four", "{4}"))
        .card_in_hand(P0, costing("Four again", "{4}"))
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = cast_named(&s, "Four");
    assert_eq!(s.stack.len(), 2, "expend 4");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23);
    assert!(s.play_permissions.is_empty());
    let s = cast_named(&s, "Four again");
    assert_eq!(s.stack.len(), 2, "expend 8");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23, "4 doesn't trigger again");
    assert_eq!(s.play_permissions.len(), 2);
    assert!(
        s.play_permissions
            .iter()
            .all(|p| p.until == PlayUntil::EndOfYourNextTurn)
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Plumecreed Mentor: "Whenever this creature or another creature you
/// control with flying enters": "with flying" is only about the other
/// creatures, so it triggers for itself when creatures lose flying.
#[test]
fn plumecreed_mentor_triggers_for_itself_without_flying() {
    let grounding = CardDefinition::enchantment(OracleId::new("Grounding"), "Grounding", "{0}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_keywords: vec![Keyword::Flying],
                ..Default::default()
            },
        }));
    let s = Scenario::new()
        .permanent(P0, grounding)
        .hand(P0, &[PLUMECREED_MENTOR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_and_resolve(&s, &PLUMECREED_MENTOR);
    let mentor = s.find_on_battlefield(P0, &PLUMECREED_MENTOR).unwrap();
    assert!(!s.has_keyword(mentor, Keyword::Flying));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty());
}

/// Fireglass Mentor: only the turn's second main phase, not a third (rule
/// 505.1b).
#[test]
fn fireglass_mentor_ignores_a_third_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREGLASS_MENTOR])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHOCK, RELENTLESS_ASSAULT])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![exiled(&s, &FOREST)]);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELENTLESS_ASSAULT,
        vec![],
        Payment::tap(&lands),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}

/// Fireglass Mentor: the third main phase of a turn isn't the second (rule
/// 505.1a).
#[test]
fn fireglass_mentor_waits_for_no_third_main_phase() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREGLASS_MENTOR])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[SHOCK, SEIZE_THE_DAY])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND])
        .build();
    let at_second_main = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::PostcombatMain && s.priority.is_some()
        })
    };
    let s = at_second_main(&s);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let face = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, face, Payment::tap(&lands[..1])));
    let mentor = vec![Target::Object(bf(&s, P0, &FIREGLASS_MENTOR))];
    let pay = Payment::tap(&lands[1..]);
    let s = resolve_top(&cast(&s, P0, &SEIZE_THE_DAY, mentor, pay));
    let s = at_second_main(&to_declare_attackers(&s));
    assert!(s.stack.is_empty(), "the third main phase");
}
