//! Casting a card later from exile or a graveyard (rule 601.3: a rule or
//! effect allows it): warp (702.185), mayhem (702.187), airbend (701.65),
//! foretell (702.143), granted flashback (702.34), the zone a spell was
//! cast from (601.2a) and a land played from (305.1), and the terms a play
//! permission comes with (601.3 conditions, 118.9 "pay life equal to its
//! mana value", 611.2 "until your next end step", additional costs).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::ability::KeywordCost;

use mtg_engine::effect::{CardDestination, CardSource, PlayTerms, PlayUntil, RestDestination};

use mtg_engine::mana::{ManaRestriction, SpecialActionKind};

use mtg_engine::state::PlayPermission;

use mtg_engine::*;

fn pay(sources: &[ObjectId], alternative: AlternativeCost) -> Payment {
    Payment {
        alternative: Some(alternative),
        ..Payment::tap(sources)
    }
}

fn cast_x_from(
    s: &GameState,
    card: ObjectId,
    x: u32,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card).x(x).payment(payment).build(),
        &ApplyFlags::NONE,
    )
}

fn named(s: &GameState, ids: &[ObjectId], name: &str) -> Option<ObjectId> {
    ids.iter()
        .copied()
        .find(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

// ----- Warp (702.185) --------------------------------------------------------

/// A 3/3 for {3}{R} with "Warp {1}{R}".
fn test_warper() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-warper"),
        "Test Warper",
        "{3}{R}",
        &["Kavu"],
        3,
        3,
    )
    .with_ability(Ability::warp("{1}{R}"))
}

/// Rules 702.185 / 702.185a: cast from hand for its warp cost, the permanent is exiled
/// at the beginning of the next end step (608.3g: the delayed trigger is
/// created as it enters); 702.185b: the warped card in exile may be cast by
/// its owner after that turn, for its mana cost.
#[test]
fn a_warped_permanent_is_exiled_at_end_step_and_cast_again_later() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 4])
        .card_in_hand(P0, test_warper())
        .library(P0, &[MOUNTAIN; 5])
        .library(P1, &[MOUNTAIN; 5])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Warper").unwrap();
    // Two Mountains pay the warp cost, not the mana cost.
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&mountains[..2])).is_err());
    let cast = cast_from(
        &s,
        P0,
        card,
        vec![],
        pay(&mountains[..2], AlternativeCost::Warp),
    )
    .unwrap();
    let spell = spell_at(&cast, 0);
    assert_eq!(
        cast.object(spell).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Warp)
    );
    assert!(cast.delayed_triggers.is_empty(), "rule 608.3g: not yet");
    let mut g = Game {
        s: resolve_top(&cast),
    };
    let warper = g.s.find_on_battlefield_named(P0, "Test Warper").unwrap();
    assert_eq!(g.s.delayed_triggers.len(), 1, "created as it entered");
    assert_eq!(
        g.s.object(warper).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Warp),
        "the permanent remembers it (400.7d)"
    );
    g.advance_to(1, Step::End);
    g.resolve_top();
    assert!(g.s.find_on_battlefield_named(P0, "Test Warper").is_none());
    let exiled = named(&g.s, &g.s.exile, "Test Warper").expect("exiled");
    assert_eq!(g.s.object(exiled).unwrap().warped_turn, Some(1));
    // Not this turn (702.185a: after the current turn has ended).
    let mountains = g.s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(cast_from(&g.s, P0, exiled, vec![], Payment::tap(&mountains)).is_err());
    g.advance_to(3, Step::PrecombatMain);
    let mountains = g.s.find_all_on_battlefield(P0, &MOUNTAIN);
    // Not for its warp cost from exile: warp is cast from hand.
    assert!(
        cast_from(
            &g.s,
            P0,
            exiled,
            vec![],
            pay(&mountains[..2], AlternativeCost::Warp)
        )
        .is_err()
    );
    let s = cast_from(&g.s, P0, exiled, vec![], Payment::tap(&mountains)).unwrap();
    let s = resolve_top(&s);
    let warper = s.find_on_battlefield_named(P0, "Test Warper").unwrap();
    assert_eq!(s.object(warper).unwrap().alternative_cost_paid, None);
    assert!(s.delayed_triggers.is_empty(), "cast normally, it stays");
}

/// Rule 702.185a: warp casts the card from its owner's hand only; a
/// countered warp spell never becomes a permanent, so nothing is exiled.
#[test]
fn warp_is_cast_from_hand_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .card_in_graveyard(P0, test_warper())
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_graveyard_named(P0, "Test Warper").unwrap();
    let err = cast_from(&s, P0, card, vec![], pay(&mountains, AlternativeCost::Warp)).unwrap_err();
    assert!(matches!(err, InvalidAction::WrongZone { .. }), "{err:?}");
    // A card without warp can't use it.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .hand(P0, &[BEAR_CUB])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(
        try_cast(
            &s,
            P0,
            &BEAR_CUB,
            vec![],
            pay(&mountains, AlternativeCost::Warp)
        )
        .is_err()
    );
}

/// Rule 702.185a: a warp cost with an X and a part that isn't mana ("Warp
/// {X}{G}", "Warp—{B}, Pay 2 life"); "you may cast this card from your
/// graveyard using its warp ability" (601.3).
#[test]
fn warp_costs_with_x_and_life_and_from_the_graveyard() {
    let xwarp = CardDefinition::creature(
        OracleId::new("test-x-warper"),
        "Test X Warper",
        "{X}{G}{G}",
        &["Insect"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(Ability::warp("{X}{G}"));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 3])
        .card_in_hand(P0, xwarp)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let card = s.find_in_hand_named(P0, "Test X Warper").unwrap();
    let s = cast_x_from(&s, card, 2, pay(&forests, AlternativeCost::Warp)).unwrap();
    let s = resolve_top(&s);
    let bug = s.find_on_battlefield_named(P0, "Test X Warper").unwrap();
    assert_eq!(
        s.object(bug).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );

    let culler = CardDefinition::creature(
        OracleId::new("test-culler"),
        "Test Culler",
        "{B}{B}",
        &["Drix"],
        2,
        2,
    )
    .with_ability(Ability::warp_from_graveyard())
    .with_ability(Ability::warp_with("{B}", vec![Cost::PayLife(2)]));
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP])
        .card_in_graveyard(P0, culler)
        .build();
    let swamp = s.find_all_on_battlefield(P0, &SWAMP);
    let card = s.find_in_graveyard_named(P0, "Test Culler").unwrap();
    // From the graveyard only with its warp cost.
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&swamp)).is_err());
    let s = cast_from(&s, P0, card, vec![], pay(&swamp, AlternativeCost::Warp)).unwrap();
    assert_eq!(s.player(P0).life, 18, "paid 2 life");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Test Culler").is_some());
    assert_eq!(s.delayed_triggers.len(), 1);
}

/// Rule 702.185a with 613.1f: "[cards] in your hand have warp [cost]": a
/// granted warp is cast like a printed one.
#[test]
fn granted_warp_is_cast_from_hand() {
    let granter =
        CardDefinition::enchantment(OracleId::new("test-warp-granter"), "Warp Granter", "{0}")
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Creature),
                ability: Box::new(Ability::warp("{R}")),
            }));
    let s = Scenario::new()
        .permanent(P0, granter)
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[BEAR_CUB])
        .build();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        pay(&mountain, AlternativeCost::Warp),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.delayed_triggers.len(), 1, "exiled at the next end step");
}

/// Rule 702.185a: "an exiled card with warp": one with a warp ability,
/// warped or not.
#[test]
fn a_card_with_warp() {
    let s = Scenario::new()
        .card_in_exile(P0, test_warper())
        .exile(P0, &[BEAR_CUB])
        .build();
    let warper = named(&s, &s.exile, "Test Warper").unwrap();
    let with_warp = ObjectFilter::card_in_exile().with_keyword_ability(KeywordAbility::Warp, true);
    assert_eq!(s.objects_matching(&with_warp, P0, None), vec![warper]);
    let without = ObjectFilter::card_in_exile().with_keyword_ability(KeywordAbility::Warp, false);
    assert_eq!(
        s.objects_matching(&without, P0, None),
        vec![s.exile.iter().copied().find(|id| *id != warper).unwrap()]
    );
}

/// Rules 702.34 / 702.34a: "an exiled card with flashback": one with a flashback
/// ability (a static ability that functions from the graveyard, but it's
/// the card's ability anywhere).
#[test]
fn a_card_with_flashback() {
    let s = Scenario::new().exile(P0, &[THINK_TWICE, BEAR_CUB]).build();
    let think = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Think Twice")
        .unwrap();
    let with = ObjectFilter::card_in_exile().with_keyword_ability(KeywordAbility::Flashback, true);
    assert_eq!(s.objects_matching(&with, P0, None), vec![think]);
    let without =
        ObjectFilter::card_in_exile().with_keyword_ability(KeywordAbility::Flashback, false);
    assert_eq!(
        s.objects_matching(&without, P0, None),
        vec![s.exile.iter().copied().find(|id| *id != think).unwrap()]
    );
}

/// "You gain 1 life. Void — You gain 3 life instead if a nonland
/// permanent left the battlefield this turn or a spell was warped this
/// turn."
fn test_void() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-void"), "Test Void", "{0}").spell(
        vec![],
        Effect::If {
            condition: Condition::void(),
            then: Box::new(Effect::gain_life(3)),
            otherwise: Some(Box::new(Effect::gain_life(1))),
        },
    )
}

/// Rule 702.185c and the void ability word (207.2c): "a spell was warped
/// this turn" is a spell cast for its warp cost; "a nonland permanent left
/// the battlefield this turn" too, but not a land.
#[test]
fn void_sees_a_warped_spell_or_a_nonland_permanent_leaving() {
    let void_life = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &OracleId::new("test-void"),
            vec![],
            Payment::default(),
        ));
        s.player(P0).life - 20
    };
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .card_in_hand(P0, test_warper())
        .card_in_hand(P0, test_void())
        .build();
    assert_eq!(void_life(&s), 1);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Warper").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![], pay(&mountains, AlternativeCost::Warp)).unwrap(),
    );
    assert_eq!(void_life(&s), 3, "a spell was warped");

    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, test_void())
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&mountain),
    ));
    assert_eq!(void_life(&s), 3, "a nonland permanent left");
}

// ----- Mayhem (702.187) ------------------------------------------------------

/// A sorcery for {2}{R}: "deals 4 damage to target creature", with
/// "Mayhem {1}{R}".
fn test_mayhem_bolt() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-mayhem-bolt"), "Mayhem Bolt", "{2}{R}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::damage(4, 0),
        )
        .with_ability(Ability::mayhem("{1}{R}"))
}

/// Rules 702.187 / 702.187a-b: a card with mayhem its owner discarded this turn may be
/// cast from their graveyard for its mayhem cost, and only then: not
/// having been discarded, not for its mana cost, not on a later turn.
#[test]
fn mayhem_casts_a_card_discarded_this_turn_from_the_graveyard() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[MOUNTAIN; 3])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, test_mayhem_bolt())
        .card_in_graveyard(P0, test_mayhem_bolt())
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let target = vec![Target::Object(bears)];
    let old = s.find_in_graveyard_named(P0, "Mayhem Bolt").unwrap();
    // Not discarded this turn.
    assert!(
        cast_from(
            &s,
            P0,
            old,
            target.clone(),
            pay(&mountains[..2], AlternativeCost::Mayhem)
        )
        .is_err()
    );
    let card = s.find_in_hand_named(P0, "Mayhem Bolt").unwrap();
    let s = discard_for_life(&s, card);
    let card = *s.player(P0).graveyard.last().unwrap();
    assert!(
        cast_from(&s, P0, card, target.clone(), Payment::tap(&mountains)).is_err(),
        "only for its mayhem cost"
    );
    let cast = cast_from(
        &s,
        P0,
        card,
        target,
        pay(&mountains[..2], AlternativeCost::Mayhem),
    )
    .unwrap();
    let spell = spell_at(&cast, 0);
    assert_eq!(
        cast.object(spell).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Mayhem)
    );
    let s = resolve_top(&cast);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard_named(P0, "Mayhem Bolt").is_some());
}

/// Rule 702.187b: the permission lasts only the turn it was discarded.
#[test]
fn mayhem_ends_with_the_turn() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[MOUNTAIN; 2])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, test_mayhem_bolt())
        .library(P0, &[MOUNTAIN; 5])
        .library(P1, &[MOUNTAIN; 5])
        .build();
    let card = s.find_in_hand_named(P0, "Mayhem Bolt").unwrap();
    let mut g = Game {
        s: discard_for_life(&s, card),
    };
    g.advance_to(3, Step::PrecombatMain);
    let card = g.s.find_in_graveyard_named(P0, "Mayhem Bolt").unwrap();
    let mountains = g.s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bears = g.s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        cast_from(
            &g.s,
            P0,
            card,
            vec![Target::Object(bears)],
            pay(&mountains, AlternativeCost::Mayhem)
        )
        .is_err()
    );
}

/// Rule 702.187c: "Mayhem" without a cost: a land discarded this turn may
/// be played from the graveyard (305.1), and the land play is from there.
#[test]
fn mayhem_without_a_cost_plays_a_land_from_the_graveyard() {
    let land = CardDefinition::land(OracleId::new("test-mayhem-land"), "Mayhem Land")
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(Ability::mayhem_without_cost());
    let s = Scenario::new()
        .permanent(P0, discarder())
        .card_in_hand(P0, land.clone())
        .card_in_graveyard(P0, land)
        .build();
    let old = s.find_in_graveyard_named(P0, "Mayhem Land").unwrap();
    let play = |s: &GameState, card| {
        apply(
            s,
            GameAction::play_land(P0, card).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(play(&s, old).is_err(), "not discarded this turn");
    let card = s.find_in_hand_named(P0, "Mayhem Land").unwrap();
    let s = discard_for_life(&s, card);
    let card = *s.player(P0).graveyard.last().unwrap();
    let s = play(&s, card).unwrap();
    assert!(s.find_on_battlefield_named(P0, "Mayhem Land").is_some());
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::LandPlayed {
            from: Zone::Graveyard(_),
            ..
        }
    )));
}

/// Rule 702.187b with 613.1f: "each nonland card in your graveyard has
/// mayhem; the mayhem cost is equal to its mana cost"; "if this spell's
/// mayhem cost was paid".
#[test]
fn granted_mayhem_costs_the_mana_cost_and_is_seen_as_paid() {
    let granter = CardDefinition::enchantment(
        OracleId::new("test-mayhem-granter"),
        "Mayhem Granter",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .not_type(CardType::Land),
        ability: Box::new(Ability::mayhem_equal_to_mana_cost()),
    }));
    // "You gain 1 life. If this spell's mayhem cost was paid, you gain 5
    // life instead."
    let spell = CardDefinition::sorcery(OracleId::new("test-mayhem-life"), "Mayhem Life", "{R}")
        .spell(
            vec![],
            Effect::If {
                condition: Condition::mayhem_cost_paid(),
                then: Box::new(Effect::gain_life(5)),
                otherwise: Some(Box::new(Effect::gain_life(1))),
            },
        );
    let s = Scenario::new()
        .permanent(P0, discarder())
        .permanent(P0, granter)
        .battlefield(P0, &[MOUNTAIN; 2])
        .card_in_hand(P0, spell.clone())
        .card_in_hand(P0, spell)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Mayhem Life").unwrap();
    let s = discard_for_life(&s, card);
    let card = *s.player(P0).graveyard.last().unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        pay(&mountains[..1], AlternativeCost::Mayhem),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20 + 1 + 5);
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-mayhem-life"),
        vec![],
        Payment::tap(&mountains[1..]),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20 + 1 + 5 + 1, "cast normally");
}

// ----- Airbend (701.65) -------------------------------------------------------

/// An instant for {W}: "Airbend target nonland permanent."
fn test_airbend() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-airbend"), "Test Airbend", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(CardType::Land),
        )],
        Effect::airbend(Objects::Target(0)),
    )
}

/// Rules 701.65 / 701.65a: airbending exiles the permanent; its owner may cast the
/// card for {2} rather than its mana cost while it remains exiled, and not
/// otherwise; 701.65b: "whenever you airbend" triggers.
#[test]
fn an_airbent_card_is_cast_from_exile_for_two() {
    let watcher =
        CardDefinition::enchantment(OracleId::new("test-airbend-watch"), "Airbend Watch", "{0}")
            .with_ability(
                Ability::triggered(
                    Trigger::On(EventFilter::bent(Who::You, Bending::Air)),
                    vec![],
                    Effect::gain_life(3),
                )
                .with_text("Whenever you airbend, you gain 3 life."),
            );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[PLAINS, SERRA_ANGEL])
        .battlefield(P0, &[PLAINS; 2])
        .card_in_hand(P0, test_airbend())
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-airbend"),
        vec![Target::Object(angel)],
        Payment::tap(&plains[..1]),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23, "rule 701.65b");
    let exiled = exiled(&s, &SERRA_ANGEL);
    assert!(s.object(exiled).unwrap().airbent);
    // Its mana cost can't be paid from exile, only {2}.
    let err = cast_from(&s, P0, exiled, vec![], Payment::tap(&plains[1..])).unwrap_err();
    assert!(matches!(err, InvalidAction::WrongZone { .. }), "{err:?}");
    let s = cast_from(
        &s,
        P0,
        exiled,
        vec![],
        pay(&plains[1..], AlternativeCost::Airbend),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Rule 701.65a: airbending a spell exiles it from the stack (the card may
/// be cast for {2}); a token airbent ceases to exist (704.5d).
#[test]
fn airbending_a_spell_or_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 2])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEAR_CUB])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-airbend-spell"), "Airbend Spell", "{W}")
                .spell(
                    vec![TargetSpec::object(ObjectFilter::spell())],
                    Effect::airbend(Objects::Target(0)),
                ),
        )
        .active_player(P1)
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::tap(&forests));
    let bears = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-airbend-spell"),
        vec![Target::Object(bears)],
        Payment::tap(&plains[..1]),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "the spell is gone from the stack");
    let exiled = exiled(&s, &BEAR_CUB);
    assert!(s.object(exiled).unwrap().airbent);
    assert_eq!(s.object(exiled).unwrap().owner, P1);

    let token = CardDefinition::creature_token("Spirit", &[], &["Spirit"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .permanent(P1, token)
        .card_in_hand(P0, test_airbend())
        .build();
    let spirit = s.find_on_battlefield_named(P1, "Spirit Token").unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-airbend"),
        vec![Target::Object(spirit)],
        Payment::tap(&plains),
    ));
    assert!(s.find_on_battlefield_named(P1, "Spirit Token").is_none());
    assert!(s.exile.is_empty(), "a token ceases to exist");
}

// ----- Foretell (702.143) -----------------------------------------------------

/// A sorcery for {3}{R}{R}: "You gain 4 life", with "Foretell {1}{R}".
fn test_foretell() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-foretell"), "Test Foretell", "{3}{R}{R}")
        .spell(vec![], Effect::gain_life(4))
        .with_ability(Ability::foretell("{1}{R}"))
}

/// Rules 702.143 / 702.143a-b: foretelling is a special action during your turn: pay
/// {2}, exile the card face down; after this turn it may be cast for its
/// foretell cost.
#[test]
fn a_foretold_card_is_cast_on_a_later_turn_for_its_foretell_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .card_in_hand(P0, test_foretell())
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[MOUNTAIN; 5])
        .library(P1, &[MOUNTAIN; 5])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Foretell").unwrap();
    let foretell = |s: &GameState, card| {
        apply(
            s,
            GameAction::Foretell {
                player: P0,
                card,
                payment: Payment::tap(&mountains),
            },
            &ApplyFlags::NONE,
        )
    };
    let bears = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(foretell(&s, bears).is_err(), "no foretell");
    let s = foretell(&s, card).unwrap();
    assert!(s.stack.is_empty(), "rule 702.143b: a special action");
    let exiled = named(&s, &s.exile, "Test Foretell").unwrap();
    let o = s.object(exiled).unwrap();
    assert!(o.face_down && o.foretold_turn == Some(1));
    assert!(s.object(mountains[0]).unwrap().tapped, "paid {{2}}");
    let mut g = Game { s };
    assert!(
        cast_from(
            &g.s,
            P0,
            exiled,
            vec![],
            pay(&[], AlternativeCost::Foretell)
        )
        .is_err(),
        "not this turn"
    );
    g.advance_to(3, Step::PrecombatMain);
    let mountains = g.s.find_all_on_battlefield(P0, &MOUNTAIN);
    let err = cast_from(&g.s, P0, exiled, vec![], Payment::tap(&mountains)).unwrap_err();
    assert!(matches!(err, InvalidAction::WrongZone { .. }), "{err:?}");
    let s = cast_from(
        &g.s,
        P0,
        exiled,
        vec![],
        pay(&mountains, AlternativeCost::Foretell),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Rule 702.143a: only during its owner's turn.
#[test]
fn foretelling_is_only_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOUNTAIN; 2])
        .card_in_hand(P0, test_foretell())
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Test Foretell").unwrap();
    assert!(
        apply(
            &s,
            GameAction::Foretell {
                player: P0,
                card,
                payment: Payment::tap(&mountains),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Granted flashback (702.34) -------------------------------------------

/// Rule 702.34a with 613.1f: "during your turn, each instant and sorcery
/// card in your graveyard has flashback; the flashback cost is equal to
/// that card's mana cost": cast from the graveyard for its mana cost, then
/// exiled; not during another player's turn.
#[test]
fn granted_flashback_equal_to_the_mana_cost() {
    let granter = CardDefinition::enchantment(
        OracleId::new("test-flashback-granter"),
        "Flashback Granter",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::YourTurn,
        ability: Box::new(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .any_type(&[CardType::Instant, CardType::Sorcery]),
            ability: Box::new(Ability::flashback_equal_to_mana_cost()),
        }),
    }));
    let s = Scenario::new()
        .permanent(P0, granter)
        .battlefield(P0, &[MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s2 = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        pay(&mountain, AlternativeCost::Flashback),
    )
    .unwrap();
    let s2 = resolve_top(&s2);
    assert_eq!(s2.player(P1).life, 17);
    assert!(
        s2.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(),
        "exiled"
    );
    // Not on the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .permanent(
            P0,
            CardDefinition::enchantment(
                OracleId::new("test-flashback-granter"),
                "Flashback Granter",
                "{0}",
            )
            .with_ability(Ability::Static(StaticAbility::Conditional {
                condition: Condition::YourTurn,
                ability: Box::new(StaticAbility::GrantAbility {
                    filter: ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[CardType::Instant, CardType::Sorcery]),
                    ability: Box::new(Ability::flashback_equal_to_mana_cost()),
                }),
            })),
        )
        .battlefield(P0, &[MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let mountain = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            pay(&mountain, AlternativeCost::Flashback)
        )
        .is_err()
    );
}

/// Rules 113.6b / 611.3a / 702.34a: "as long as [condition] and this card
/// is in your graveyard, it has flashback {1}{R}" (Viral Spawning): its own
/// static ability works from the graveyard, giving it flashback only while
/// the condition holds; cast with it, it's exiled; it has no flashback in
/// the hand.
#[test]
fn a_cards_own_conditional_flashback_in_the_graveyard() {
    let card = || {
        CardDefinition::sorcery(OracleId::new("test-own-flashback"), "Own Flashback", "{R}")
            .spell(vec![], Effect::draw(1))
            .with_ability(Ability::flashback_as_long_as(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature().you_control()),
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
                "{1}{R}",
            ))
    };
    let id = OracleId::new("test-own-flashback");
    let board = |creature: bool| {
        let mut scenario = Scenario::new()
            .card_in_graveyard(P0, card())
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .library(P0, &[FOREST]);
        if creature {
            scenario = scenario.battlefield(P0, &[GRIZZLY_BEARS]);
        }
        scenario.build()
    };
    // With the condition: castable from the graveyard for {1}{R}, then
    // exiled.
    let s = board(true);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let in_graveyard = s.find_in_graveyard(P0, &id).unwrap();
    assert!(mtg_engine::queries::can_cast(&s, in_graveyard, false, None));
    let cast = cast_from(
        &s,
        P0,
        in_graveyard,
        vec![],
        pay(&mountains, AlternativeCost::Flashback),
    )
    .unwrap();
    let s = resolve_top(&cast);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert!(s.find_in_graveyard(P0, &id).is_none(), "exiled");
    assert!(
        s.exile
            .iter()
            .any(|e| s.object(*e).unwrap().card.oracle_id == Some(id.clone()))
    );
    // Without it: no flashback.
    let s = board(false);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let in_graveyard = s.find_in_graveyard(P0, &id).unwrap();
    assert!(!mtg_engine::queries::can_cast(
        &s,
        in_graveyard,
        false,
        None
    ));
    assert!(
        cast_from(
            &s,
            P0,
            in_graveyard,
            vec![],
            pay(&mountains, AlternativeCost::Flashback)
        )
        .is_err()
    );
    // In the hand it doesn't have flashback, whatever the condition.
    let s = Scenario::new()
        .card_in_hand(P0, card())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let in_hand = s.find_in_hand(P0, &id).unwrap();
    assert!(
        !s.abilities_of(in_hand)
            .iter()
            .any(|a| matches!(a, Ability::Flashback(_)))
    );
}

// ----- Cast and played from zones (601.2a, 305.1) ----------------------------

/// Rule 601.2a: "whenever you cast a spell from exile" sees the zone the
/// spell was cast from; "spells you cast from your graveyard cost {1}
/// less" judges a card being cast by the zone it's in.
#[test]
fn spells_cast_from_a_zone() {
    let watcher =
        CardDefinition::enchantment(OracleId::new("test-exile-watch"), "Exile Watch", "{0}")
            .with_ability(
                Ability::triggered(
                    Trigger::On(
                        EventFilter::cast(Who::You, ObjectFilter::spell()).from(FilterZone::Exile),
                    ),
                    vec![],
                    Effect::gain_life(2),
                )
                .with_text("Whenever you cast a spell from exile, you gain 2 life."),
            )
            .with_ability(Ability::Static(StaticAbility::CostReduction {
                spells: ObjectFilter::in_zone(FilterZone::Any).cast_from(FilterZone::Graveyard),
                amount: 1,
                per: None,
            }));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[OPT])
        .card_in_exile(P0, test_airbend())
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 5])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    // From hand: no trigger.
    let s1 = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::tap(&islands[..1])));
    assert_eq!(s1.player(P0).life, 20);
    // Think Twice's flashback {2}{U} costs {1}{U} from the graveyard.
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s2 = cast_from(
        &s,
        P0,
        think,
        vec![],
        pay(&islands[..2], AlternativeCost::Flashback),
    )
    .unwrap();
    let spell = spell_at(&s2, 0);
    assert_eq!(
        s2.object(spell).unwrap().cast_from_zone,
        Some(Zone::Graveyard(P0))
    );
}

/// Rule 601.2a: a spell cast from exile, with a play permission.
#[test]
fn a_spell_cast_from_exile_triggers_from_exile_abilities() {
    let watcher =
        CardDefinition::enchantment(OracleId::new("test-exile-watch"), "Exile Watch", "{0}")
            .with_ability(
                Ability::triggered(
                    Trigger::On(
                        EventFilter::cast(Who::You, ObjectFilter::spell()).from(FilterZone::Exile),
                    ),
                    vec![],
                    Effect::gain_life(2),
                )
                .with_text("Whenever you cast a spell from exile, you gain 2 life."),
            );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[FOREST; 2])
        .exile(P0, &[BEAR_CUB])
        .build();
    let bears = exiled(&s, &BEAR_CUB);
    let mut s = s;
    s.play_permissions.push(PlayPermission {
        player: P0,
        card: bears,
        until: PlayUntil::EndOfTurn,
        granted_on_turn: 1,
        granted_by: None,
        free: false,
        cast_only: false,
        any_mana: false,
        any_color: false,
        colorless_as_any_color: false,
        extra_generic: 0,
        extra_mana: None,
        extra_generic_unless_targets: None,
        lands_enter_tapped: false,
        permanents_enter_tapped: false,
        exiled_instead_of_graveyard: false,
        life_for_mana_value: false,
        waterbend_for_mana_value: false,
        condition: None,
        group: None,
        group_plays: 1,
        spell_max_mana_value: None,
        library_bottom_instead_of_graveyard: false,
        spells: None,
        source: None,
        generic_reduction: 0,
        one_of_each_type: vec![],
        while_resolving: false,
    });
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Play permissions and their terms (601.3, 118.9, 611.2) -----------------

fn permission(s: &mut GameState, card: ObjectId, terms: impl FnOnce(&mut PlayPermission)) {
    let mut p = PlayPermission {
        player: P0,
        card,
        until: PlayUntil::EndOfTurn,
        granted_on_turn: s.turn.number,
        granted_by: None,
        free: false,
        cast_only: false,
        any_mana: false,
        any_color: false,
        extra_generic: 0,
        extra_mana: None,
        extra_generic_unless_targets: None,
        lands_enter_tapped: false,
        permanents_enter_tapped: false,
        exiled_instead_of_graveyard: false,
        life_for_mana_value: false,
        waterbend_for_mana_value: false,
        condition: None,
        group: None,
        group_plays: 1,
        spell_max_mana_value: None,
        library_bottom_instead_of_graveyard: false,
        spells: None,
        source: None,
        generic_reduction: 0,
        one_of_each_type: vec![],
        colorless_as_any_color: false,
        while_resolving: false,
    };
    terms(&mut p);
    s.play_permissions.push(p);
}

/// Rule 601.3: "you may play it if you control a Kavu": the permission
/// applies only while its condition holds.
#[test]
fn a_conditional_play_permission() {
    let kavu = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::creature().you_control().subtype("Bear")),
            what: Aggregate::Count,
        },
        n: 1,
    };
    let s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .exile(P0, &[BEAR_CUB, FOREST])
        .build();
    let mut s = s;
    for card in s.exile.clone() {
        permission(&mut s, card, |p| p.condition = Some(kavu.clone()));
    }
    let bears = exiled(&s, &BEAR_CUB);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).is_err());
    let forest = exiled(&s, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = Scenario::new().battlefield(P0, &[BEAR_CUB]).add_to(&s);
    let s2 = cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).unwrap();
    assert_eq!(s2.stack.len(), 1);
    let s3 = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(
        s3.history.this_turn.iter().any(|e| matches!(
            e,
            GameEvent::LandPlayed {
                from: Zone::Exile,
                ..
            }
        )),
        "rule 305.1: played from exile"
    );
}

/// Rules 118.9 / 118.9b: "if you cast a spell this way, pay life equal to
/// its mana value rather than pay its mana cost": the permission requires
/// that alternative cost (X counts, 202.3e); nothing else allows it.
#[test]
fn a_permission_requiring_life_equal_to_mana_value() {
    let mut s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .exile(P0, &[BEAR_CUB])
        .hand(P0, &[LLANOWAR_ELVES])
        .build();
    let bears = exiled(&s, &BEAR_CUB);
    permission(&mut s, bears, |p| p.life_for_mana_value = true);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let err = cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).unwrap_err();
    assert!(
        matches!(err, InvalidAction::InvalidChoice { .. }),
        "{err:?}"
    );
    let s2 = cast_from(
        &s,
        P0,
        bears,
        vec![],
        pay(&[], AlternativeCost::LifeEqualToManaValue),
    )
    .unwrap();
    assert_eq!(s2.player(P0).life, 18);
    assert!(!s2.object(forests[0]).unwrap().tapped);
    // Not for a card cast from hand.
    assert!(
        try_cast(
            &s,
            P0,
            &LLANOWAR_ELVES,
            vec![],
            pay(&[], AlternativeCost::LifeEqualToManaValue)
        )
        .is_err()
    );
}

/// Rule 601.3: "you may play a card exiled with [this]": each of the cards
/// may be the one, chosen as it's played; playing one uses the permission
/// up for the others.
#[test]
fn a_permission_to_play_one_of_several_cards() {
    let granter = CardDefinition::artifact(OracleId::new("test-one-of"), "One Of", "{3}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![],
                Effect::MayPlay {
                    what: Objects::Matching(ObjectFilter::card_in_exile()),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        up_to: Some(1),
                        ..PlayTerms::default()
                    },
                },
            )
            .with_text("{0}: Until end of turn, you may play a card exiled with this."),
        );
    let s = Scenario::new()
        .permanent(P0, granter)
        .battlefield(P0, &[FOREST, FOREST])
        .exile(P0, &[BEAR_CUB, LLANOWAR_ELVES, FOREST])
        .build();
    let source = s.find_on_battlefield_named(P0, "One Of").unwrap();
    let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bears = exiled(&s, &BEAR_CUB);
    let elves = exiled(&s, &LLANOWAR_ELVES);
    assert!(
        cast_from(&s, P0, elves, vec![], Payment::tap(&forests[..1])).is_ok(),
        "either may be the one"
    );

    let s = cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).unwrap();

    assert!(s.play_permissions.is_empty(), "used up for all of them");
    let s = resolve_top(&s);
    assert!(cast_from(&s, P0, elves, vec![], Payment::default()).is_err());
}

/// Rule 601.3: "until end of turn, for each nonland card type, you may cast
/// a spell of that type from among the exiled cards without paying its mana
/// cost": one spell for each type, a spell of several types counting as the
/// one its caster names (Aminatou's Augury's ruling: one artifact creature
/// as the artifact card, another as the creature card).
#[test]
fn a_permission_to_cast_one_spell_of_each_type() {
    let granter = CardDefinition::artifact(OracleId::new("test-one-each"), "One Each", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::MayPlay {
                what: Objects::Matching(ObjectFilter::card_in_exile()),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: true,
                cast_only: true,
                terms: PlayTerms {
                    one_of_each_type: vec![
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Instant,
                    ],
                    ..PlayTerms::default()
                },
            },
        ));
    let s = Scenario::new()
        .permanent(P0, granter)
        .exile(
            P0,
            &[
                ORNITHOPTER,
                ADAPTIVE_AUTOMATON,
                BEAR_CUB,
                LIGHTNING_BOLT,
                LAVA_AXE,
                FOREST,
            ],
        )
        .build();
    let source = s.find_on_battlefield_named(P0, "One Each").unwrap();
    let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
    let cast_as = |s: &GameState, card: &OracleId, t: Option<CardType>| {
        apply(
            s,
            GameAction::cast(P0, exiled(s, card))
                .permanent_type(t)
                .payment(free())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let types = |s: &GameState, card: &OracleId| -> Vec<CardType> {
        let info = queries::cast_info(s, exiled(s, card), false).unwrap();
        info.permanent_types.iter().map(|c| c.card_type).collect()
    };
    // A type nobody named, a land, or paying as usual: not this way.
    let axe = exiled(&s, &LAVA_AXE);
    assert!(cast_from(&s, P0, axe, vec![Target::Player(P1)], free()).is_err());
    let forest = exiled(&s, &FOREST);
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Several types: the caster names one of them.
    assert_eq!(
        types(&s, &ORNITHOPTER),
        [CardType::Artifact, CardType::Creature]
    );
    assert!(queries::can_cast(&s, exiled(&s, &ORNITHOPTER), false, None));
    assert!(cast_as(&s, &ORNITHOPTER, None).is_err());
    assert!(cast_as(&s, &ORNITHOPTER, Some(CardType::Instant)).is_err());
    let s = resolve_top(&cast_as(&s, &ORNITHOPTER, Some(CardType::Artifact)).unwrap());

    // The artifact is used: the other artifact creature is the creature.
    assert!(types(&s, &ADAPTIVE_AUTOMATON).is_empty());
    assert!(cast_as(&s, &ADAPTIVE_AUTOMATON, Some(CardType::Artifact)).is_err());
    assert!(cast_as(&s, &BEAR_CUB, None).is_ok(), "or the Bear is");
    let after = resolve_top(&cast_as(&s, &ADAPTIVE_AUTOMATON, None).unwrap());
    assert!(cast_as(&after, &BEAR_CUB, None).is_err());
    assert!(!queries::can_cast(
        &after,
        exiled(&after, &BEAR_CUB),
        false,
        None
    ));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert!(cast_as(&resolve_top(&s), &BEAR_CUB, None).is_ok());
}

/// A permanent with a static ability.
fn with_static(name: &str, st: StaticAbility) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{3}")
        .with_ability(Ability::Static(st))
}

/// Rules 601.3 / 702.8a / 607.2a: "you may cast cards exiled with [this],
/// and you may cast them as though they had flash": the flash permission's
/// filter is judged relative to the permanent that has it.
#[test]
fn cast_as_though_it_had_flash_relative_to_its_source() {
    let exiled_with_it = || ObjectFilter::card_in_exile().exiled_with_source();
    let vault = CardDefinition::enchantment(OracleId::new("test-vault"), "Vault", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::ExileWithSource(Objects::Target(0)),
        ))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: exiled_with_it(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: exiled_with_it(),
        }));
    let s = Scenario::new()
        .step(Step::Upkeep)
        .permanent(P0, vault)
        .battlefield(P0, &[FOREST, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .build();
    let vault = s
        .find_on_battlefield(P0, &OracleId::new("test-vault"))
        .unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vault,
            0,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    let cub = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Rules 601.3b / 202.3e: a static permission "you may cast spells with
/// mana value 3 or less from the top of your library" judges an {X} spell
/// as proposed, with its X: Fireball ({X}{R}) with X = 2, not X = 3.
#[test]
fn a_permission_with_a_mana_value_judges_the_x_chosen() {
    let s = Scenario::new()
        .permanent(
            P0,
            with_static(
                "Small Top",
                StaticAbility::MayPlay {
                    exiled_instead_of_graveyard: false,
                    filter: ObjectFilter::card_in_library()
                        .you_control()
                        .top_of_library()
                        .max_mana_value(3),
                    cast_only: true,
                    free: false,
                    once_per_type: false,
                    condition: None,
                    additional_costs: vec![],
                    life_for_mana_value: false,
                },
            ),
        )
        .library(P0, &[FIREBALL])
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
    assert!(with_x(3).is_err(), "mana value 4");
    assert!(with_x(2).is_ok(), "mana value 3");
}

/// Rules 601.3 / 118.9b: a static permission "you may play cards from the
/// top of your library. If you cast a spell this way, pay life equal to its
/// mana value rather than pay its mana cost" requires that cost when it's
/// what lets the card be cast.
#[test]
fn a_static_permission_requiring_life_equal_to_mana_value() {
    let s = Scenario::new()
        .permanent(
            P0,
            with_static(
                "Top Deck",
                StaticAbility::MayPlay {
                    exiled_instead_of_graveyard: false,
                    filter: ObjectFilter::card_in_library()
                        .you_control()
                        .top_of_library(),
                    cast_only: false,
                    free: false,
                    once_per_type: false,
                    condition: None,
                    additional_costs: vec![],
                    life_for_mana_value: true,
                },
            ),
        )
        .battlefield(P0, &[FOREST; 2])
        .library(P0, &[BEAR_CUB, FOREST])
        .hand(P0, &[LLANOWAR_ELVES])
        .build();
    let top = s.player(P0).library[0];
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(cast_from(&s, P0, top, vec![], Payment::tap(&forests)).is_err());
    let s2 = cast_from(
        &s,
        P0,
        top,
        vec![],
        pay(&[], AlternativeCost::LifeEqualToManaValue),
    )
    .unwrap();
    assert_eq!(s2.player(P0).life, 18);
    assert!(
        try_cast(
            &s,
            P0,
            &LLANOWAR_ELVES,
            vec![],
            pay(&[], AlternativeCost::LifeEqualToManaValue)
        )
        .is_err(),
        "not for a card cast from hand"
    );
}

/// Rules 118.9 / 601.3: "[spells] may be cast without paying their mana
/// costs" lets them be cast for free from wherever they may be cast, but
/// doesn't let them be cast from anywhere else.
#[test]
fn a_static_free_cast_doesnt_let_cards_be_cast_from_other_zones() {
    let s = Scenario::new()
        .permanent(
            P0,
            with_static(
                "Free Instants",
                StaticAbility::cast_without_paying_mana_cost(
                    ObjectFilter::spell().with_type(CardType::Instant),
                    Who::You,
                ),
            ),
        )
        .hand(P0, &[LIGHTNING_BOLT, LLANOWAR_ELVES])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let in_graveyard = s.player(P0).graveyard[0];
    assert!(
        cast_from(&s, P0, in_graveyard, vec![Target::Player(P1)], free()).is_err(),
        "no permission to cast it from the graveyard"
    );
    assert!(try_cast(&s, P0, &LLANOWAR_ELVES, vec![], free()).is_err());

    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], free());

    assert_eq!(resolve_top(&s).player(P1).life, 17);
}

/// Rules 102.1 / 118.9: "the first spell each player casts during each of
/// their turns may be cast without paying its mana cost": the active
/// player's first spell only.
#[test]
fn a_free_cast_for_the_first_spell_during_each_players_turn() {
    let s = Scenario::new()
        .permanent(
            P0,
            with_static(
                "First Free",
                StaticAbility::cast_without_paying_mana_cost(
                    ObjectFilter::spell()
                        .controlled_by(ControllerFilter::ActivePlayer)
                        .nth_spell_this_turn(1),
                    Who::Any,
                ),
            ),
        )
        .hand(P0, &[LIGHTNING_BOLT, LAVA_SPIKE])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], free());
    // P1, given priority, isn't the active player.
    let theirs = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s2 = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s2.priority, Some(P1));
    assert!(cast_from(&s2, P1, theirs, vec![Target::Player(P0)], free()).is_err());
    assert!(
        try_cast(&s, P0, &LAVA_SPIKE, vec![Target::Player(P1)], free()).is_err(),
        "only the first spell"
    );
}

/// Rules 611.2f / 118.9: "the next [creature] spell you cast this turn can
/// be cast without paying its mana cost" applies to the next matching
/// spell, and is used up by it whether or not it was cast for free.
#[test]
fn the_next_matching_spell_may_be_cast_without_paying_its_mana_cost() {
    let next = CardDefinition::artifact(OracleId::new("test-next"), "Next Free", "{3}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![],
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell().with_type(CardType::Creature),
                    ability: Box::new(Ability::Static(StaticAbility::cast_without_paying_mana_cost(ObjectFilter::spell(), Who::You))),
                },
            )
            .with_text("{0}: The next creature spell you cast this turn can be cast without paying its mana cost."),
        );
    let s = Scenario::new()
        .permanent(P0, next)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT, LLANOWAR_ELVES, BEAR_CUB])
        .build();
    let source = s.find_on_battlefield_named(P0, "Next Free").unwrap();
    let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
    assert!(
        try_cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], free()).is_err(),
        "not a creature spell"
    );

    let freely = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], free()));
    assert!(freely.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        try_cast(&freely, P0, &LLANOWAR_ELVES, vec![], free()).is_err(),
        "used up"
    );
    // Paid for normally, the next creature spell still uses it up.
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let paid = resolve_top(&cast(
        &s,
        P0,
        &LLANOWAR_ELVES,
        vec![],
        Payment::tap(&[forest]),
    ));
    assert!(try_cast(&paid, P0, &BEAR_CUB, vec![], free()).is_err());
}

/// Rule 611.2a: "until your next end step, you may play those cards": the
/// permission lasts through the other players' turns and ends as its
/// player's end step begins.
#[test]
fn a_permission_until_your_next_end_step() {
    let mut s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FOREST; 2])
        .exile(P0, &[BEAR_CUB])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bears = exiled(&s, &BEAR_CUB);
    permission(&mut s, bears, |p| p.until = PlayUntil::YourNextEndStep);
    let mut g = Game { s };
    g.advance_to(2, Step::PrecombatMain);
    assert_eq!(g.s.play_permissions.len(), 1, "still there on its turn");
    g.advance_to(2, Step::End);
    assert!(
        g.s.play_permissions.is_empty(),
        "ended as the end step began"
    );
}

/// Rule 611.2a: "until the beginning of your next upkeep, you may play that
/// card": the permission lasts through the other player's turn and ends as
/// its player's upkeep begins.
#[test]
fn a_permission_until_your_next_upkeep() {
    let mut s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .exile(P0, &[BEAR_CUB])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bears = exiled(&s, &BEAR_CUB);
    permission(&mut s, bears, |p| p.until = PlayUntil::YourNextUpkeep);
    let mut g = Game { s };
    g.advance_to(2, Step::End);
    assert_eq!(g.s.play_permissions.len(), 1, "through the other turn");
    g.advance_to(3, Step::Upkeep);
    assert!(g.s.play_permissions.is_empty(), "ended as the upkeep began");
}

/// Rules 611.2a / 500.4: "until your next turn" ends as the next turn of
/// the player whose effect gave the permission begins, whoever may play the
/// card: P0 lets P1 play a card until P0's next turn.
#[test]
fn a_permission_until_your_next_turn() {
    let mut s = Scenario::new()
        .battlefield(P0, &[FOREST; 2])
        .exile(P1, &[BEAR_CUB])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bears = exiled(&s, &BEAR_CUB);
    permission(&mut s, bears, |p| {
        p.player = P1;
        p.until = PlayUntil::YourNextTurn;
        p.granted_by = Some(P0);
    });
    let mut g = Game { s };
    g.advance_to(2, Step::End);
    assert_eq!(g.s.play_permissions.len(), 1, "through P1's turn");
    g.advance_to(3, Step::Upkeep);
    assert!(g.s.play_permissions.is_empty(), "ended as P0's turn began");
}

/// "Each player can't play cards from their hand until your next turn"
/// (`StaticAbility::CantPlayFromHand`, given by
/// `Effect::player_gets` inside `Effect::UntilYourNextTurn`).
fn test_lockdown() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-lockdown"), "Test Lockdown", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                PlayerRef::EachPlayer,
                StaticAbility::CantPlayFromHand,
            ))),
        )
        .with_text("{T}: Until your next turn, players can't play cards from their hand."),
    )
}

/// Rules 101.2, 601.2a, 305.1: a player who "can't play cards from their
/// hand" casts no spell and plays no land from it, while a card in exile
/// they may play stays playable (a land too); the ability ends as the
/// effect's controller's next turn begins.
#[test]
fn players_who_cant_play_cards_from_their_hand() {
    let mut s = Scenario::new()
        .turn(3)
        .permanent(P0, test_lockdown())
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT, FOREST])
        .hand(P1, &[FOREST])
        .exile(P0, &[PLAINS])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let plains = exiled(&s, &PLAINS);
    permission(&mut s, plains, |p| p.until = PlayUntil::WhileExiled);
    let lockdown = s.find_on_battlefield_named(P0, "Test Lockdown").unwrap();
    let s = resolve_top(&activate(&s, P0, lockdown, 0, vec![], Payment::default()).unwrap());
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "no spell from the hand"
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "no land from the hand"
    );
    let s = act(&s, GameAction::play_land(P0, plains).build());
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some(), "from exile");
    // P1 is locked too, on their turn.
    let mut g = Game { s };
    g.advance_to(4, Step::PrecombatMain);
    let forest = g.s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &g.s,
            GameAction::play_land(P1, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    g.advance_to(5, Step::PrecombatMain);
    let forest = g.s.find_in_hand(P0, &FOREST).unwrap();
    let s = act(&g.s, GameAction::play_land(P0, forest).build());
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 1, "it ended");
}

/// Rules 601.3 / 118.8: "you may cast this card from your graveyard by
/// discarding a card in addition to paying its other costs"; a static
/// permission may ask for costs too ("by removing three counters from among
/// creatures you control").
#[test]
fn casting_from_the_graveyard_with_additional_costs() {
    let symbiosis = CardDefinition::sorcery(OracleId::new("test-grave-cost"), "Grave Cost", "{G}")
        .spell(vec![], Effect::gain_life(3))
        .with_ability(Ability::CastFromGraveyardWithCosts(vec![Cost::DiscardCard]));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_graveyard(P0, symbiosis)
        .hand(P0, &[BEAR_CUB])
        .build();
    let forest = s.find_all_on_battlefield(P0, &FOREST);
    let card = s.find_in_graveyard_named(P0, "Grave Cost").unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::tap(&forest)).is_err(),
        "the discard is required"
    );
    let bears = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(bears)],
            ..Payment::tap(&forest)
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());

    // "During your turn, you may cast creature spells from among cards you
    // own exiled with this by removing three counters from among creatures
    // you control in addition to paying their other costs."
    let dissident =
        CardDefinition::enchantment(OracleId::new("test-dissident"), "Dissident", "{0}")
            .with_ability(Ability::Static(StaticAbility::MayPlay {
                exiled_instead_of_graveyard: false,
                filter: ObjectFilter::card_in_exile()
                    .you_own()
                    .with_type(CardType::Creature),
                cast_only: true,
                free: false,
                once_per_type: false,
                condition: Some(Condition::YourTurn),
                additional_costs: vec![Cost::remove_counters_from(
                    ObjectFilter::creature().you_control(),
                    None,
                    3,
                )],
                life_for_mana_value: false,
            }));
    let s = Scenario::new()
        .permanent(P0, dissident)
        .battlefield(P0, &[FOREST, FOREST, SERRA_ANGEL])
        .counters(P0, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 3)
        .exile(P0, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = exiled(&s, &BEAR_CUB);
    assert!(cast_from(&s, P0, bears, vec![], Payment::tap(&forests)).is_err());
    let s = cast_from(
        &s,
        P0,
        bears,
        vec![],
        Payment {
            additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
                angel,
                CounterKind::PlusOnePlusOne,
                3,
            )])],
            ..Payment::tap(&forests)
        },
    )
    .unwrap();
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// A permanent with "spells you cast [filter] cost {1} less".
fn discount_for(name: &str, spells: ObjectFilter) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::Static(StaticAbility::CostReduction {
            spells,
            amount: 1,
            per: None,
        }),
    )
}

/// Rules 601.2a / 601.2f: the card is on the stack when its total cost is
/// determined, so a reduction for spells cast from anywhere other than the
/// hand knows the spell is being cast from the hand and doesn't apply.
#[test]
fn a_not_from_hand_reduction_doesnt_apply_to_a_spell_cast_from_hand() {
    let s = Scenario::new()
        .permanent(
            P0,
            discount_for(
                "Not From Hand",
                ObjectFilter::in_zone(FilterZone::Any).not_cast_from_hand(),
            ),
        )
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 5])
        .build();
    let island = s.find_all_on_battlefield(P0, &ISLAND);
    // Think Twice ({1}{U}) from hand still costs {1}{U}.
    assert!(try_cast(&s, P0, &THINK_TWICE, vec![], Payment::tap(&island)).is_err());
}

/// Rules 601.2a / 601.2f: "spells you cast from your graveyard cost {1}
/// less" doesn't reduce a spell cast from the hand.
#[test]
fn a_from_graveyard_reduction_doesnt_apply_to_a_spell_cast_from_hand() {
    let s = Scenario::new()
        .permanent(
            P0,
            discount_for(
                "From Graveyard",
                ObjectFilter::in_zone(FilterZone::Any).cast_from(FilterZone::Graveyard),
            ),
        )
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 5])
        .build();
    let island = s.find_all_on_battlefield(P0, &ISLAND);
    assert!(try_cast(&s, P0, &THINK_TWICE, vec![], Payment::tap(&island)).is_err());
}

/// Rules 601.2a / 601.2f: a reduction for spells not cast from the hand
/// applies to one cast from the graveyard (flashback {2}{U} costs {1}{U}).
#[test]
fn a_not_from_hand_reduction_applies_to_a_spell_cast_from_the_graveyard() {
    let s = Scenario::new()
        .permanent(
            P0,
            discount_for(
                "Not From Hand",
                ObjectFilter::in_zone(FilterZone::Any).not_cast_from_hand(),
            ),
        )
        .battlefield(P0, &[ISLAND; 2])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 5])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let think = s.find_in_graveyard(P0, &THINK_TWICE).unwrap();
    let s = cast_from(
        &s,
        P0,
        think,
        vec![],
        pay(&islands, AlternativeCost::Flashback),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// "Reveal the top card of your library. You may play that card without
/// paying its mana cost. If you don't, exile it" (Djinn of Wishes).
fn wish() -> CardDefinition {
    let it = || Objects::named("taken");
    CardDefinition::sorcery(OracleId::new("test-wish"), "Test Wish", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(1),
                filter: ObjectFilter::in_zone(FilterZone::Any),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::if_else(
                Condition::Matches {
                    what: it(),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                },
                Effect::Optional {
                    effect: Box::new(Effect::PlayLand(it())),
                },
                Effect::CastIfAble {
                    less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: it(),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
            ),
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_library().among(Objects::named("taken")),
            )),
        ]),
    )
}

/// Rules 701.18a / 305.2a: a land played while a spell resolves is the
/// turn's land play; 305.2b: one that can't be played is exiled instead
/// here ("if you don't, exile it").
#[test]
fn play_a_land_while_a_spell_resolves() {
    let position = |played_already: bool| {
        let mut s = Scenario::new()
            .card_in_hand(P0, wish())
            .library(P0, &[FOREST, ISLAND]);
        if played_already {
            s = s.hand(P0, &[MOUNTAIN]);
        }
        let s = s.build();
        if played_already {
            play_land(&s, P0, &MOUNTAIN)
        } else {
            s
        }
    };
    let s = position(false);
    let card = s.find_in_hand_named(P0, "Test Wish").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.lands_played_this_turn(P0), 1);
    assert!(s.exile.is_empty());

    // With the land play used, it can't be played: it's exiled.
    let s = position(true);
    let card = s.find_in_hand_named(P0, "Test Wish").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// "You may cast target instant card from a graveyard, and mana of any type
/// can be spent to cast that spell."
fn any_mana_recaster(any_mana: bool) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-recast"), "Test Recast", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Instant),
        )],
        Effect::CastIfAble {
            less: 0,
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            free: false,
            optional: true,
            exiled_instead_of_graveyard: false,
            cost: None,
            any_mana,
            transformed: false,
            face_down: false,
            spell_max_mana_value: None,
            spells: None,
        },
    )
}

/// Rules 608.2g / 609.4b: a spell cast while an effect resolves, "and mana
/// of any type can be spent to cast that spell": blue mana pays Shock's
/// {R}; without it, it can't.
#[test]
fn casting_during_resolution_with_mana_of_any_type() {
    let position = |any_mana| {
        Scenario::new()
            .card_in_hand(P0, any_mana_recaster(any_mana))
            .graveyard(P1, &[SHOCK])
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let cast_shock = |s: &GameState| {
        let recast = s.find_in_hand_named(P0, "Test Recast").unwrap();
        let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
        let s = resolve_top(
            &cast_from(
                s,
                P0,
                recast,
                vec![Target::Object(shock)],
                Payment::default(),
            )
            .unwrap(),
        );
        cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(cast_shock(&position(false)).is_err());
    let s = resolve_top(&cast_shock(&position(true)).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(
        s.find_in_graveyard(P1, &SHOCK).is_some(),
        "its owner's graveyard"
    );
}

// ----- Harmonize (702.180) ---------------------------------------------------

/// A sorcery for {U}: "Draw a card", with "Harmonize {3}{U}".
fn test_harmonize_whisper() -> CardDefinition {
    CardDefinition::sorcery(
        OracleId::new("test-harmonize-whisper"),
        "Harmonic Whisper",
        "{U}",
    )
    .spell(vec![], Effect::draw(1))
    .with_ability(Ability::harmonize("{3}{U}"))
}

/// Paying the harmonize cost, tapping `tapped` (if any) to reduce it.
fn harmonizing(tapped: Option<ObjectId>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Harmonize),
        additional: tapped.into_iter().map(AdditionalCost::Harmonize).collect(),
        ..Payment::from_pool()
    }
}

fn harmonize_position(blue: u32) -> GameState {
    Scenario::new()
        .battlefield(P0, &[HILL_GIANT, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_graveyard(P0, test_harmonize_whisper())
        .card_in_hand(P0, test_harmonize_whisper())
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, blue)
        .build()
}

/// Rules 702.180 / 702.180a: a card with harmonize is cast from its owner's graveyard
/// by paying its harmonize cost rather than its mana cost, and is exiled as
/// it leaves the stack (here, as it resolves).
#[test]
fn harmonize_casts_from_the_graveyard_and_exiles_the_card() {
    let s = harmonize_position(4);
    let card = s.find_in_graveyard_named(P0, "Harmonic Whisper").unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "not for its mana cost from the graveyard"
    );
    let cast = cast_from(&s, P0, card, vec![], harmonizing(None)).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{3}}{{U}} paid");
    let spell = spell_at(&cast, 0);
    assert_eq!(
        cast.object(spell).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Harmonize)
    );
    let s = resolve_top(&cast);
    assert_eq!(s.player(P0).hand.len(), 2, "drew a card");
    assert!(s.find_in_graveyard_named(P0, "Harmonic Whisper").is_none());
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Harmonic Whisper")
            .count(),
        1
    );
}

/// Rule 702.180a: harmonize casts the card from the graveyard only.
#[test]
fn harmonize_is_cast_from_the_graveyard_only() {
    let s = harmonize_position(4);
    let card = s.find_in_hand_named(P0, "Harmonic Whisper").unwrap();
    assert!(cast_from(&s, P0, card, vec![], harmonizing(None)).is_err());
}

/// Rules 702.180a-b / 118.7a: tapping an untapped creature you control
/// reduces the total cost by generic mana equal to its power (only generic
/// mana: Hill Giant's 3 takes {3}{U} to {U}); the creature is tapped as the
/// cost is paid.
#[test]
fn harmonize_taps_a_creature_to_reduce_the_generic_cost_by_its_power() {
    let s = harmonize_position(1);
    let card = s.find_in_graveyard_named(P0, "Harmonic Whisper").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], harmonizing(Some(bear))).is_err(),
        "Bear Cub's 2 leaves {{1}}{{U}}"
    );
    let cast = cast_from(&s, P0, card, vec![], harmonizing(Some(giant))).unwrap();
    assert!(cast.object(giant).unwrap().tapped);
    assert!(!cast.object(bear).unwrap().tapped);
    assert!(cast.player(P0).mana_pool.is_empty());
}

/// Rule 702.180a: "up to one untapped creature you control": not a tapped
/// one, not an opponent's, not two; and only when the harmonize cost is
/// paid.
#[test]
fn harmonize_taps_at_most_one_untapped_creature_you_control() {
    let s = harmonize_position(4);
    let card = s.find_in_graveyard_named(P0, "Harmonic Whisper").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P0, card, vec![], harmonizing(Some(theirs))).is_err());
    let mut both = harmonizing(Some(giant));
    both.additional.push(AdditionalCost::Harmonize(bear));
    assert!(cast_from(&s, P0, card, vec![], both).is_err());
    let tapped = Scenario::new()
        .battlefield_tapped(P0, &[HILL_GIANT])
        .card_in_graveyard(P0, test_harmonize_whisper())
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card2 = tapped
        .find_in_graveyard_named(P0, "Harmonic Whisper")
        .unwrap();
    let tapped_giant = tapped.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(cast_from(&tapped, P0, card2, vec![], harmonizing(Some(tapped_giant))).is_err());
    // Not one also tapped for mana while paying.
    let elves = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .card_in_graveyard(P0, test_harmonize_whisper())
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card3 = elves
        .find_in_graveyard_named(P0, "Harmonic Whisper")
        .unwrap();
    let elf = elves.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let mut double = harmonizing(Some(elf));
    double.mana_sources = Payment::tap(&[elf]).mana_sources;
    assert!(cast_from(&elves, P0, card3, vec![], double).is_err());
    assert!(cast_from(&elves, P0, card3, vec![], harmonizing(Some(elf))).is_ok());
    // A creature named without the harmonize cost.
    let hand = s.find_in_hand_named(P0, "Harmonic Whisper").unwrap();
    let named = Payment {
        additional: vec![AdditionalCost::Harmonize(giant)],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, hand, vec![], named).is_err());
}

/// Rules 702.180a / 601.2f: the reduction applies to the total cost, after
/// increases: Thalia's {1} more is reduced too ({3}{U} + {1} - 5 = {U}).
#[test]
fn harmonize_reduces_the_total_cost_with_its_increases() {
    let big = CardDefinition::creature(
        OracleId::new("test-five-power"),
        "Five Power",
        "{5}",
        &[],
        5,
        5,
    );
    let s = Scenario::new()
        .battlefield(P1, &[THALIA_GUARDIAN_OF_THRABEN])
        .permanent(P0, big)
        .card_in_graveyard(P0, test_harmonize_whisper())
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_graveyard_named(P0, "Harmonic Whisper").unwrap();
    let five = s.find_on_battlefield_named(P0, "Five Power").unwrap();
    let cast = cast_from(&s, P0, card, vec![], harmonizing(Some(five))).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty());
}

/// Rule 702.180a: "exile this card instead of putting it anywhere else any
/// time it would leave the stack": countered, it's exiled too.
#[test]
fn a_countered_harmonize_spell_is_exiled() {
    let s = Scenario::new()
        .card_in_graveyard(P0, test_harmonize_whisper())
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let card = s.find_in_graveyard_named(P0, "Harmonic Whisper").unwrap();
    let s = cast_from(&s, P0, card, vec![], harmonizing(None)).unwrap();
    let spell = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.exile.len(), 1);
}

/// Rule 601.3: "You may cast this card from your graveyard if a creature
/// died this turn": refused before a creature dies, allowed after.
#[test]
fn casting_from_the_graveyard_if_a_condition_holds() {
    let revenant = CardDefinition::creature(
        OracleId::new("Test Revenant"),
        "Test Revenant",
        "{0}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(Ability::CastFromGraveyardIf(
        Condition::creature_died_this_turn(),
    ));
    let s = Scenario::new()
        .card_in_graveyard(P0, revenant)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Revenant")
        .unwrap();
    let refused = cast_from(&s, P0, card, vec![], Payment::default());
    assert!(refused.is_err(), "no creature died this turn");
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let revenant = s.find_on_battlefield_named(P0, "Test Revenant").unwrap();
    assert!(s.object(revenant).unwrap().cast_from_graveyard);
}

/// Rules 601.3 / 613.1f: "creature cards in your graveyard gain 'You may
/// cast this card from your graveyard' until end of turn": a card given
/// the ability by an effect may be cast from there; one put there after
/// the effect began isn't affected (611.2c), nor a noncreature card.
#[test]
fn a_granted_cast_from_graveyard_ability_lets_the_card_be_cast() {
    let granter = CardDefinition::sorcery(OracleId::new("test-feast"), "Test Feast", "{0}").spell(
        vec![],
        Effect::Continuous {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            ),
            kind: ContinuousEffectKind::GainAbility(Box::new(Ability::CastFromGraveyardWithCosts(
                vec![],
            ))),
            until_end_of_turn: true,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, granter)
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
    let card = s.find_in_hand_named(P0, "Test Feast").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature card"
    );
    // Grizzly Bears dies after the effect began.
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let dead = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, dead, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// An artifact whose `{0}` ability lets its controller play the cards in
/// exile until `until`, on `terms`.
fn exile_granter(until: PlayUntil, free: bool, terms: PlayTerms) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-granter"), "Test Granter", "{3}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::MayPlay {
                what: Objects::Matching(ObjectFilter::card_in_exile()),
                choose: None,
                until,
                free,
                cast_only: true,
                terms,
            },
        )
        .with_text("{0}: You may cast the exiled cards."),
    )
}

/// Rules 601.3 / 118.9: "you may cast that card without paying its mana
/// cost" lets it be cast only that way, whoever owns it: neither for its
/// mana cost nor for another cost. The client is told so.
#[test]
fn a_card_that_may_be_cast_free_isnt_cast_for_its_mana_cost() {
    let s = Scenario::new()
        .permanent(
            P0,
            exile_granter(PlayUntil::EndOfTurn, true, PlayTerms::default()),
        )
        .exile(P0, &[LIGHTNING_BOLT])
        .exile(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let granter = s.find_on_battlefield_named(P0, "Test Granter").unwrap();
    let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
    for bolt in s.exile.clone() {
        let at = || vec![Target::Player(P1)];
        assert!(cast_from(&s, P0, bolt, at(), Payment::from_pool()).is_err());
        let info = queries::cast_info(&s, bolt, false).unwrap();
        let ways: Vec<_> = info
            .keyword_costs
            .iter()
            .map(|k| (k.alternative, k.required))
            .collect();
        assert_eq!(ways, [(AlternativeCost::WithoutPayingManaCost, true)]);
        let s = resolve_top(&cast_from(&s, P0, bolt, at(), free()).unwrap());
        assert_eq!(s.player(P1).life, 17);
    }
}

/// With another effect letting it be cast for its mana cost, either will do.
#[test]
fn a_card_with_a_free_and_an_ordinary_permission_is_cast_either_way() {
    let mut s = Scenario::new()
        .permanent(
            P0,
            exile_granter(PlayUntil::EndOfTurn, true, PlayTerms::default()),
        )
        .permanent(
            P0,
            exile_granter(PlayUntil::EndOfTurn, false, PlayTerms::default()),
        )
        .exile(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    for granter in s.permanents_controlled_by(P0) {
        s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
    }
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    for payment in [Payment::from_pool(), free()] {
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], payment).unwrap();
    }
}

/// Rules 614.1a / 400.7h: "You may cast that card this turn without paying
/// its mana cost. If that spell would be put into a graveyard, put it on
/// the bottom of its owner's library instead."
#[test]
fn a_spell_cast_this_way_goes_to_the_bottom_of_the_library_instead() {
    let s = Scenario::new()
        .permanent(
            P0,
            exile_granter(
                PlayUntil::EndOfTurn,
                true,
                PlayTerms {
                    library_bottom_instead_of_graveyard: true,
                    ..PlayTerms::default()
                },
            ),
        )
        .exile(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .build();
    let granter = s.find_on_battlefield_named(P0, "Test Granter").unwrap();
    let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.player(P0).graveyard.is_empty());
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Lightning Bolt");
}

/// Rules 601.2f / 118.7a / 702.125a: "You may cast it. That spell has
/// undaunted": it costs {1} less for each opponent, never less than its
/// colored mana.
#[test]
fn a_spell_cast_this_way_costs_less() {
    let left = |less: Option<Amount>, card: &OracleId| {
        let terms = PlayTerms {
            less,
            ..PlayTerms::default()
        };
        let s = Scenario::new()
            .permanent(P0, exile_granter(PlayUntil::WhileExiled, false, terms))
            .exile(P0, std::slice::from_ref(card))
            .mana(P0, ManaType::Green, 3)
            .build();
        let granter = s.find_on_battlefield_named(P0, "Test Granter").unwrap();
        let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
        let s = cast_from(&s, P0, exiled(&s, card), vec![], Payment::from_pool()).unwrap();
        s.player(P0).mana_pool.total()
    };
    let opponents = Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::All(vec![])),
    };
    assert_eq!(left(None, &GRIZZLY_BEARS), 1);
    assert_eq!(left(Some(opponents.clone()), &GRIZZLY_BEARS), 2);
    assert_eq!(left(Some(opponents), &LLANOWAR_ELVES), 2);
}

/// Rules 601.3 / 614.1a: "Until end of turn, you may cast instant and
/// sorcery spells from any graveyard. If a spell cast this way would be put
/// into a graveyard, exile it instead": a player's static permission with
/// the rider.
#[test]
fn a_static_permission_exiling_spells_cast_this_way() {
    let granter = CardDefinition::artifact(OracleId::new("test-great-work"), "Great Work", "{3}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::MayPlay {
                    filter: ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Instant, CardType::Sorcery]),
                    cast_only: true,
                    free: false,
                    once_per_type: false,
                    condition: None,
                    additional_costs: vec![],
                    life_for_mana_value: false,
                    exiled_instead_of_graveyard: true,
                })]),
            )
            .with_text(
                "{0}: Until end of turn, you may cast instants and sorceries from any graveyard.",
            ),
        );
    let s = Scenario::new()
        .permanent(P0, granter)
        .graveyard(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let granter = s.find_on_battlefield_named(P0, "Great Work").unwrap();
    let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.player(P1).graveyard.is_empty());
    exiled(&s, &LIGHTNING_BOLT);
}

/// Rule 601.3: "until the end of your next turn, you may cast an instant or
/// sorcery spell from among those exiled cards": only an instant or sorcery
/// spell (an Adventure that is one counts), and only one.
#[test]
fn a_permission_for_one_instant_or_sorcery_spell() {
    let s = Scenario::new()
        .permanent(
            P0,
            exile_granter(
                PlayUntil::EndOfYourNextTurn,
                false,
                PlayTerms {
                    up_to: Some(1),
                    spells: Some(
                        ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                    ),
                    ..PlayTerms::default()
                },
            ),
        )
        .exile(
            P0,
            &[LIGHTNING_BOLT, BEAR_CUB, GOLLUM_SILENT_SLINKER_MEAGER_MEAL],
        )
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let granter = s.find_on_battlefield_named(P0, "Test Granter").unwrap();
    let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
    let cub = exiled(&s, &BEAR_CUB);
    let gollum = exiled(&s, &GOLLUM_SILENT_SLINKER_MEAGER_MEAL);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
    assert!(
        cast_from(&s, P0, gollum, vec![], Payment::from_pool()).is_err(),
        "a creature spell"
    );
    let s = cast_adventure(
        &s,
        P0,
        gollum,
        vec![Target::Unchosen, Target::Player(P0)],
        Payment::from_pool(),
    )
    .expect("its sorcery Adventure");
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "only one"
    );
}

/// "You may play the exiled cards this turn. You may cast Equipment spells
/// this way without paying their mana costs." (Nahiri, Forged in Fury):
/// two permissions for each card.
fn two_permissions_granter() -> CardDefinition {
    let exiled = || Objects::Matching(ObjectFilter::card_in_exile());
    CardDefinition::artifact(OracleId::new("test-granter"), "Test Granter", "{3}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::seq(vec![
                Effect::MayPlay {
                    what: exiled(),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
                Effect::MayPlay {
                    what: exiled(),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: true,
                    terms: PlayTerms {
                        spells: Some(ObjectFilter::spell().subtype("Equipment")),
                        ..PlayTerms::default()
                    },
                },
            ]),
        )
        .with_text("{0}: You may play the exiled cards this turn."),
    )
}

/// Rules 601.3 / 118.9: a card two effects let be played is cast by
/// whichever permission its player chooses: an Equipment spell for free by
/// the second, or paying its mana cost by either; a card the free one
/// doesn't cover only by paying; a land played by the first.
#[test]
fn a_card_with_two_play_permissions_is_cast_by_either() {
    let s = Scenario::new()
        .permanent(P0, two_permissions_granter())
        .exile(P0, &[LOXODON_WARHAMMER, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let granter = s.find_on_battlefield_named(P0, "Test Granter").unwrap();
    let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
    let warhammer = exiled(&s, &LOXODON_WARHAMMER);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let forest = exiled(&s, &FOREST);
    let after = cast_from(&s, P0, warhammer, vec![], free()).expect("free by the second");
    assert_eq!(after.player(P0).mana_pool.total(), 4);
    let after = cast_from(&s, P0, warhammer, vec![], Payment::from_pool()).expect("or paying");
    assert_eq!(after.player(P0).mana_pool.total(), 1);
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).is_err(),
        "only Equipment spells are free"
    );
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_ok());
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_ok(),
        "the first lets it be played"
    );
    // The queries offer the free cast of the Equipment only.
    let alternatives = |id| {
        queries::cast_info(&s, id, false)
            .map(|i| {
                i.keyword_costs
                    .iter()
                    .map(|k| k.alternative)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    assert!(alternatives(warhammer).contains(&AlternativeCost::WithoutPayingManaCost));
    assert!(!alternatives(bolt).contains(&AlternativeCost::WithoutPayingManaCost));
}

/// A sorcery with jump-start: "Test Leap {1}{U}: Draw a card. Jump-start".
fn test_jump_starter() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-leap"), "Test Leap", "{1}{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::jump_start())
}

/// Rule 702.133a: jump-start casts the card from its owner's graveyard by
/// discarding a card in addition to its other costs, and the card is exiled
/// as it leaves the stack. Without the discard it can't be cast from there.
#[test]
fn jump_start_casts_from_the_graveyard_with_a_discard_then_exiles() {
    let s = Scenario::new()
        .card_in_graveyard(P0, test_jump_starter())
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 2)
        .build();
    let leap = s.find_in_graveyard_named(P0, "Test Leap").unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(&s, P0, leap, vec![], Payment::from_pool()).is_err(),
        "the discard is required"
    );
    let discarding = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    // The queries offer it, with the discard.
    let offered = queries::cast_action(&s, leap, false, None).expect("castable");
    assert!(matches!(&offered, GameAction::CastSpell { payment, .. }
        if payment.additional.contains(&AdditionalCost::Discard(bears))));
    let cast = cast_from(&s, P0, leap, vec![], discarding.clone()).unwrap();
    assert!(
        cast.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "discarded"
    );
    let s2 = resolve_top(&cast);
    assert_eq!(s2.player(P0).hand.len(), 1, "drew a card");
    assert_eq!(
        in_exile_named(&s2, "Test Leap"),
        1,
        "exiled as it left the stack"
    );
    assert!(s2.find_in_graveyard_named(P0, "Test Leap").is_none());

    // Cast from the hand, it's an ordinary spell: no discard, and it goes
    // to the graveyard.
    let s = Scenario::new()
        .card_in_hand(P0, test_jump_starter())
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 2)
        .build();
    let leap = s.find_in_hand_named(P0, "Test Leap").unwrap();
    let s = resolve_top(&cast_from(&s, P0, leap, vec![], Payment::from_pool()).unwrap());
    assert_eq!(in_exile_named(&s, "Test Leap"), 0);
}

fn in_exile_named(s: &GameState, name: &str) -> usize {
    s.exile
        .iter()
        .filter(|&&id| s.object(id).is_some_and(|o| o.card.name == name))
        .count()
}

/// Rule 611.2a: "until your next end step, each player may play the card
/// they exiled this way": "your" is the granting effect's controller's,
/// whoever may play the card. P0 lets P1 play a card during P0's end step:
/// it lasts through P1's end step and ends as P0's next end step begins.
#[test]
fn a_permission_until_the_granting_players_next_end_step() {
    let mut s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[FOREST; 2])
        .exile(P1, &[BEAR_CUB])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bears = exiled(&s, &BEAR_CUB);
    permission(&mut s, bears, |p| {
        p.player = P1;
        p.until = PlayUntil::YourNextEndStep;
        p.granted_by = Some(P0);
    });
    let mut g = Game { s };
    g.advance_to(2, Step::End);
    assert_eq!(g.s.play_permissions.len(), 1, "through P1's end step");
    g.advance_to(3, Step::PrecombatMain);
    assert_eq!(g.s.play_permissions.len(), 1, "and P0's next turn");
    g.advance_to(3, Step::End);
    assert!(
        g.s.play_permissions.is_empty(),
        "ended as P0's end step began"
    );
}

/// A "{T}: You may cast a creature spell from your graveyard this turn. If
/// you do, it enters with a finality counter on it and is a Vampire in
/// addition to its other types" artifact.
fn crypt_door() -> CardDefinition {
    use mtg_engine::effect::CharacteristicChanges;
    CardDefinition::artifact(OracleId::new("test-crypt-door"), "Crypt Door", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::MayPlay {
                    filter: ObjectFilter::card_in_graveyard()
                        .you_control()
                        .with_type(CardType::Creature),
                    cast_only: true,
                    free: false,
                    once_per_type: false,
                    condition: Some(Condition::PermissionUnusedThisTurn),
                    additional_costs: vec![],
                    life_for_mana_value: false,
                    exiled_instead_of_graveyard: false,
                }),
                Ability::Static(StaticAbility::GrantToPlayedThisWay(Box::new(
                    Ability::Static(StaticAbility::EntersWithCounters {
                        filter: ObjectFilter::attached_self(),
                        counter: CounterKind::finality(),
                        count: 1.into(),
                        condition: None,
                    }),
                ))),
                Ability::Static(StaticAbility::PlayedThisWayEntersAs(
                    CharacteristicChanges {
                        add_subtypes: vec!["Vampire".into()],
                        ..Default::default()
                    },
                )),
            ]),
        ),
    )
}

/// Rules 611.2e / 614.1c / 601.3: a permission to cast one creature spell
/// from the graveyard that says it "enters with a finality counter on it
/// and is a Vampire in addition to its other types": the permanent enters
/// with the counter and is a Vampire as it enters, for as long as it stays
/// on the battlefield; the permission covers one spell only.
#[test]
fn a_permission_carries_a_counter_and_a_type_the_permanent_enters_with() {
    let s = Scenario::new()
        .permanent(P0, crypt_door())
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let door = s.find_on_battlefield_named(P0, "Crypt Door").unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, door, 0, vec![], Payment::default()).unwrap());
    let s = cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap();
    assert!(
        cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err(),
        "one creature spell only"
    );
    let s = resolve_top(&s);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(cub).unwrap().counter(&CounterKind::finality()), 1);
    let is_vampire = |s: &GameState| {
        s.characteristics(cub)
            .is_some_and(|c| c.has_subtype("Vampire") && c.has_subtype("Bear"))
    };
    assert!(is_vampire(&s), "a Vampire in addition to its other types");
    // It lasts: the next turn, it's still a Vampire.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(is_vampire(&s), "still a Vampire");
    assert!(s.entering_with.is_empty());
}

/// Rules 611.2e / 400.7: a spell cast with such a permission that never
/// enters (countered) leaves nothing behind for a later object.
#[test]
fn a_countered_spell_cast_with_an_entering_change_leaves_nothing_behind() {
    let s = Scenario::new()
        .permanent(P0, crypt_door())
        .graveyard(P0, &[BEAR_CUB])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let door = s.find_on_battlefield_named(P0, "Crypt Door").unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&activate(&s, P0, door, 0, vec![], Payment::default()).unwrap());
    let s = cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.entering_with.len(), 1, "waiting for the spell to enter");
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "countered");
    assert!(s.entering_with.is_empty());
}

/// Rule 601.3: "you may play up to two of those cards until the end of your
/// next turn" (March of Reckless Joy): any two of the exiled cards, each
/// chosen as it's played (the card's ruling); the second ends the
/// permission for the rest. Exiling a red card from hand made {3}{R} cost
/// {1}{R}.
#[test]
fn a_permission_to_play_up_to_two_cards_ends_after_the_second() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_RECKLESS_JOY, LIGHTNING_BOLT])
        .library(P0, &[SHOCK, OPT, PLAINS, ISLAND])
        .battlefield(P0, &[MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let march = s.find_in_hand(P0, &MARCH_OF_RECKLESS_JOY).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, march)
            .x(3)
            .payment(Payment {
                additional: vec![AdditionalCost::Exile(bolt)],
                ..Payment::from_pool()
            })
            .build(),
    ));
    let shock = exiled(&s, &SHOCK);
    let opt = exiled(&s, &OPT);
    let plains = exiled(&s, &PLAINS);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    // A land counts as one of the two.
    let s = act(&s, GameAction::play_land(P0, plains).build());
    assert!(cast_from(&s, P0, opt, vec![], Payment::tap(&[island])).is_err());
}

// ----- Spells judged as cast (601.2b-c, 709.3, 712.9, 716.3) -----------------

/// Rules 601.2b-c / 716.3: "you may cast the exiled card ... if it's an
/// instant spell with mana value 2 or less" is judged on the spell as
/// proposed: an adventurer creature card (Two-Headed Hunter) may be cast as
/// its instant Adventure (Twice the Rage, mana value 2), not as the creature.
#[test]
fn cast_if_able_spell_type_is_judged_on_the_spell_as_proposed() {
    let s = Scenario::new()
        .hand(P0, &[DISCOVER_THE_IMPOSSIBLE])
        .library(P0, &[TWO_HEADED_HUNTER_TWICE_THE_RAGE])
        .unknown_library(P0, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hunter = s.player(P0).library[0];
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISCOVER_THE_IMPOSSIBLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![hunter]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a free cast offer, got {:?}", s.pending);
    };
    let card = *card;
    assert!(
        cast_from(&s, P0, card, vec![], free()).is_err(),
        "the creature spell isn't an instant"
    );
    let s =
        resolve_top(&cast_adventure(&s, P0, card, vec![Target::Object(bears)], free()).unwrap());
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Rules 601.2b-c / 716.3: "cast up to two instant and/or sorcery spells
/// with total mana value 6 or less" counts the spells as cast: an adventurer
/// card from the hand may be cast as its instant Adventure (mana value 2,
/// though the card is a creature with mana value 5), and the total left
/// shrinks with each spell (a 5 then refuses a 2, allows a 1).
#[test]
fn cast_any_number_total_mana_value_is_judged_on_the_spells_as_cast() {
    let s = Scenario::new()
        .hand(
            P0,
            &[INVOKE_CALAMITY, TWO_HEADED_HUNTER_TWICE_THE_RAGE, LAVA_AXE],
        )
        .graveyard(P0, &[LIGHTNING_BOLT, LIGHTNING_STRIKE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let hunter = s
        .find_in_hand(P0, &TWO_HEADED_HUNTER_TWICE_THE_RAGE)
        .unwrap();
    let axe = s.find_in_hand(P0, &LAVA_AXE).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let strike = s.find_in_graveyard(P0, &LIGHTNING_STRIKE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVOKE_CALAMITY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastAnyOf { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    // The creature isn't an instant or sorcery spell.
    assert!(cast_from(&s, P0, hunter, vec![], free()).is_err());
    // Its Adventure is, with mana value 2.
    let adventure = cast_adventure(&s, P0, hunter, vec![Target::Object(bears)], free()).unwrap();
    assert!(cast_from(&adventure, P0, bolt, vec![Target::Player(P1)], free()).is_ok());
    // Lava Axe (5) leaves 1: Lightning Strike (2) is too much, Lightning Bolt (1) fits.
    let s = cast_from(&s, P0, axe, vec![Target::Player(P1)], free()).unwrap();
    assert!(cast_from(&s, P0, strike, vec![Target::Player(P1)], free()).is_err());
    let mut s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 12, "5 and 3 damage");
}

/// Rules 601.2c / 601.2f / 601.3: "you may cast target instant or sorcery
/// card from your graveyard this turn. If that spell doesn't target a
/// creature you control, it costs {8} more to cast this way": the increase
/// is judged with the targets chosen.
#[test]
fn a_permission_cost_increase_unless_the_spell_targets_something() {
    let advocate = CardDefinition::sorcery(OracleId::new("test-advocate"), "Test Advocate", "{0}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .you_own(),
            )],
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    extra_generic: 8,
                    extra_generic_unless_targets: Some(ObjectFilter::creature().you_control()),
                    exiled_instead_of_graveyard: true,
                    ..Default::default()
                },
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, advocate)
        .graveyard(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let growth = s.find_in_graveyard(P0, &GIANT_GROWTH).unwrap();
    let card = s.find_in_hand_named(P0, "Test Advocate").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(growth)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let growth = s.find_in_graveyard(P0, &GIANT_GROWTH).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            growth,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "{{G}} plus {{8}}"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            growth,
            vec![Target::Object(mine)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(mine), Some(5));
    assert!(
        s.find_in_graveyard(P0, &GIANT_GROWTH).is_none(),
        "exiled instead"
    );
}

/// Rules 614.1c / 400.7h-i: "you may play target permanent card from your
/// graveyard this turn. If you do, it enters tapped": a creature spell cast
/// this way becomes a tapped creature, a land played this way enters
/// tapped.
#[test]
fn a_permanent_played_with_a_permission_enters_tapped() {
    let staff = CardDefinition::artifact(OracleId::new("test-staff"), "Staff", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())],
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    permanents_enter_tapped: true,
                    ..Default::default()
                },
            },
        )
        .with_text("{T}: You may play target card from your graveyard this turn. If you do, it enters tapped."),
    );
    let s = Scenario::new()
        .permanent(P0, staff)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let staff = s.find_on_battlefield_named(P0, "Staff").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            staff,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped, "entered tapped");
}

/// Rule 702.143c: "if this spell was foretold": the spell was a foretold
/// card before it was cast (here cast for its foretell cost, X included);
/// cast from hand it wasn't.
#[test]
fn a_spell_that_was_foretold() {
    let tale = || {
        CardDefinition::sorcery(
            OracleId::new("test-foretold-tale"),
            "Foretold Tale",
            "{1}{R}",
        )
        .spell(
            vec![],
            Effect::If {
                condition: Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::spell().with(Predicate::WasForetold),
                },
                then: Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                }),
                otherwise: Some(Box::new(Effect::gain_life(1))),
            },
        )
        .with_ability(Ability::foretell("{X}{X}{R}"))
    };
    // From hand: 1 life.
    let s = Scenario::new()
        .card_in_hand(P0, tale())
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-foretold-tale"),
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 21);
    // Foretold, then cast for {X}{X}{R} with X = 3: 3 life.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 9])
        .card_in_hand(P0, tale())
        .library(P0, &[MOUNTAIN; 5])
        .library(P1, &[MOUNTAIN; 5])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let card = s.find_in_hand_named(P0, "Foretold Tale").unwrap();
    let s = apply(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::tap(&mountains[..2]),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let exiled = named(&s, &s.exile, "Foretold Tale").unwrap();
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let mountains = g.s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = apply(
        &g.s,
        GameAction::cast(P0, exiled)
            .x(3)
            .payment(pay(&mountains[..7], AlternativeCost::Foretell))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 106.6 / 116.2h: mana that may be spent only to foretell pays a
/// foretell's {2}; "a card with foretell" is matched as a keyword ability.
#[test]
fn foretell_with_mana_spendable_only_to_foretell() {
    let rock = |n: &str| {
        CardDefinition::artifact(OracleId::new(n), n, "{0}").with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Blue]),
                restriction: Some(ManaRestriction {
                    special_actions: vec![SpecialActionKind::Foretell],
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
    };
    let s = Scenario::new()
        .permanent(P0, rock("test-rock-a"))
        .permanent(P0, rock("test-rock-b"))
        .card_in_hand(P0, test_foretell())
        .build();
    let rocks: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name.starts_with("test-rock"))
        .map(|o| o.id)
        .collect();
    let card = s.find_in_hand_named(P0, "Test Foretell").unwrap();
    assert!(
        s.objects_matching(
            &ObjectFilter::card_in_hand().with_keyword_ability(KeywordAbility::Foretell, true),
            P0,
            None
        )
        .contains(&card)
    );
    let s = apply(
        &s,
        GameAction::Foretell {
            player: P0,
            card,
            payment: Payment::tap(&rocks),
        },
        &ApplyFlags::NONE,
    )
    .expect("the restricted mana pays the {2}");
    assert!(named(&s, &s.exile, "Test Foretell").is_some());
}

/// Rules 702.143a / 702.143d-e / 118.7a: "each nonland card in your hand
/// without foretell has foretell; its foretell cost is its mana cost
/// reduced by {2}" (the foretold card keeps that cost in exile, where the
/// grant no longer reaches it); "foretelling cards costs {1} less and can
/// be done on any player's turn"; "whenever you foretell a card" triggers.
#[test]
fn granted_foretell_foretelling_statics_and_the_foretell_event() {
    let devourer = CardDefinition::enchantment(OracleId::new("test-devourer"), "Devourer", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_hand()
                .you_own()
                .not_type(CardType::Land)
                .with_keyword_ability(KeywordAbility::Foretell, false),
            ability: Box::new(Ability::Foretell(KeywordCost::ItsManaCostLess(2))),
        }))
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Foretold).by(Who::You)),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::Static(StaticAbility::Foretelling {
            costs_less: 1,
            any_turn: true,
            first_free: false,
        }));
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, devourer)
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN; 5])
        .library(P1, &[MOUNTAIN; 5])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    // On the opponent's turn, for {1}.
    let s = apply(
        &s,
        GameAction::Foretell {
            player: P0,
            card: bears,
            payment: Payment::tap(&[mountain]),
        },
        &ApplyFlags::NONE,
    )
    .expect("any turn, for {1}");
    assert_eq!(s.stack.len(), 1, "the foretell trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    let exiled = *s.exile.last().unwrap();
    // On P0's turn: {1}{G} reduced by {2} is {G}.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.pending.is_none()
    });
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, exiled)
            .payment(Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::tap(&[forest])
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .expect("its foretell cost is {G}");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rules 305.1 / 101.2: "your opponents can't play land cards from
/// graveyards" stops a permission to play lands from a graveyard, not lands
/// from the hand.
#[test]
fn opponents_cant_play_lands_from_graveyards() {
    let warden = CardDefinition::enchantment(OracleId::new("test-warden"), "Test Warden", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_play_lands_from(
            Who::Opponent,
            FilterZone::Graveyard,
        )));
    let s = Scenario::new()
        .battlefield(P0, &[CRUCIBLE_OF_WORLDS])
        .permanent(P1, warden)
        .graveyard(P0, &[FOREST])
        .hand(P0, &[ISLAND])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, forest).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, island).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// Rules 601.3 / 305.1 / 609.4b / 401.5: "Choose target opponent. Until end
/// of turn, you may look at the top card of their library any time, you may
/// play the top card of their library, and you may spend mana as though it
/// were mana of any color to cast spells this way": the player abilities
/// name the opponent chosen as the effect resolved; the top card is cast
/// with mana of any type, then the new top card, a land, is played under
/// the caster's control; only the top card is playable or seen.
#[test]
fn a_player_may_play_the_top_card_of_a_chosen_opponents_library() {
    let theirs = || {
        ObjectFilter::card_in_library()
            .owned_by(ControllerFilter::TargetPlayer(0))
            .top_of_library()
    };
    let spying = CardDefinition::sorcery(OracleId::new("test-spying"), "Spying", "{0}").spell(
        vec![TargetSpec::opponent()],
        Effect::grant_player_abilities(vec![
            Ability::Static(StaticAbility::MayLookAt(theirs())),
            Ability::Static(StaticAbility::may_play(theirs())),
            Ability::Static(StaticAbility::AnyManaForSpells { spells: theirs() }),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spying)
        .library(P1, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let library = s.player(P1).library.clone();
    let spying = s.find_in_hand_named(P0, "Spying").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spying,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.visible_to(library[0], P0) && !s.visible_to(library[1], P0));
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, library[1]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the top card"
    );
    let s = resolve_top(&cast_from(&s, P0, library[0], vec![], Payment::from_pool()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().owner, P1);
    assert!(s.visible_to(library[1], P0), "the new top card");
    let s = act(&s, GameAction::play_land(P0, library[1]).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(!s.visible_to(library[2], P1), "not to its owner");
}

/// Rule 601.3 / Muldrotha's reminder ("if a card has multiple permanent
/// types, choose one as you play it") and its ruling: an artifact creature
/// cast as the creature spell leaves the artifact spell for another
/// artifact creature. With two types to choose from the cast names one
/// (`cast_info` lists them); with one left there's nothing to choose.
#[test]
fn a_card_of_several_permanent_types_counts_as_the_type_chosen() {
    let s = Scenario::new()
        .battlefield(P0, &[MULDROTHA_THE_GRAVETIDE])
        .battlefield(P0, &[FOREST; 3])
        .graveyard(P0, &[ORNITHOPTER, ADAPTIVE_AUTOMATON])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let automaton = s.find_in_graveyard(P0, &ADAPTIVE_AUTOMATON).unwrap();
    let info = queries::cast_info(&s, thopter, false).unwrap();
    let types: Vec<CardType> = info.permanent_types.iter().map(|c| c.card_type).collect();
    assert_eq!(types, vec![CardType::Artifact, CardType::Creature]);
    assert!(info.permanent_types.iter().all(|c| !c.label.is_empty()));
    assert!(
        cast_from(&s, P0, thopter, vec![], Payment::default()).is_err(),
        "the type is chosen"
    );
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, thopter)
            .permanent_type(CardType::Creature)
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    let info = queries::cast_info(&s, automaton, false).unwrap();
    assert!(info.permanent_types.is_empty(), "only the artifact is left");
    assert!(
        apply(
            &s,
            GameAction::cast(P0, automaton)
                .permanent_type(CardType::Creature)
                .payment(Payment::tap(&forests))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the creature spell is used"
    );
    let s = resolve_top(&cast_from(&s, P0, automaton, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.find_on_battlefield(P0, &ADAPTIVE_AUTOMATON).is_some());
}

/// Rule 305.1 / Muldrotha: an artifact land played from the graveyard is
/// the land played this way; the artifact spell is still available.
#[test]
fn an_artifact_land_played_by_muldrotha_is_its_land() {
    let seat =
        CardDefinition::land(OracleId::new("test-seat"), "Test Seat").also_type(CardType::Artifact);
    let s = Scenario::new()
        .battlefield(P0, &[MULDROTHA_THE_GRAVETIDE])
        .card_in_graveyard(P0, seat)
        .graveyard(P0, &[ORNITHOPTER])
        .build();
    let seat = s.find_in_graveyard_named(P0, "Test Seat").unwrap();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let s = act(&s, GameAction::play_land(P0, seat).build());
    assert!(s.find_on_battlefield_named(P0, "Test Seat").is_some());
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, thopter)
            .permanent_type(CardType::Artifact)
            .build(),
    ));
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

/// Rule 400.7 / Muldrotha's ruling ("if you ... then have a new Muldrotha
/// come under your control in the same turn, you may play another land or
/// spell of that type"): each permanent's permission counts its own types.
#[test]
fn each_permanent_type_permission_counts_its_own_uses() {
    let gravetide = CardDefinition::creature(
        OracleId::new("test-gravetide"),
        "Test Gravetide",
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .any_type(&CardType::PERMANENT_TYPES),
        cast_only: false,
        free: false,
        once_per_type: true,
        condition: Some(Condition::YourTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
    }));
    let s = Scenario::new()
        .permanent(P0, gravetide.clone())
        .permanent(P0, gravetide)
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[PLAINS])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], Payment::tap(&forests[..2])).unwrap());
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::tap(&forests[2..])).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        cast_from(&s, P0, lions, vec![], Payment::tap(&plains)).is_err(),
        "both creature spells used"
    );
}

/// Rules 601.3 / 113.6f: "you may cast this card from your graveyard or
/// from exile": its owner casts it from either zone, at normal timing and
/// paying its costs; a card without the ability can't be cast from exile,
/// and an opponent can't cast it from exile.
#[test]
fn rule_601_3_a_card_that_may_be_cast_from_graveyard_or_exile() {
    let immortal = || {
        CardDefinition::creature(
            OracleId::new("test-immortal"),
            "Test Immortal",
            "{1}",
            &["Goblin"],
            2,
            1,
        )
        .with_ability(Ability::may_cast_this_from(FilterZone::Graveyard))
        .with_ability(Ability::may_cast_this_from(FilterZone::Exile))
    };
    let plain = CardDefinition::creature(
        OracleId::new("test-mortal"),
        "Test Mortal",
        "{1}",
        &["Goblin"],
        2,
        1,
    );
    let find = |s: &GameState, name: &str| {
        s.exile
            .iter()
            .chain(s.player(P0).graveyard.iter())
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    // From exile.
    let s = Scenario::new()
        .card_in_exile(P0, immortal())
        .card_in_exile(P0, plain)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = find(&s, "Test Immortal");
    let mortal = find(&s, "Test Mortal");
    assert!(queries::can_cast(&s, card, false, None));
    assert!(queries::cast_info(&s, card, false).is_ok());
    assert!(!queries::can_cast(&s, mortal, false, None));
    assert!(cast_from(&s, P0, mortal, vec![], Payment::from_pool()).is_err());
    let after = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        after
            .find_on_battlefield_named(P0, "Test Immortal")
            .is_some()
    );
    // It still pays its mana cost.
    let broke = Scenario::new().card_in_exile(P0, immortal()).build();
    let c = find(&broke, "Test Immortal");
    assert!(cast_from(&broke, P0, c, vec![], Payment::from_pool()).is_err());
    // Normal timing: not while the opponent has priority on their turn.
    let theirs = Scenario::new()
        .active_player(P1)
        .card_in_exile(P0, immortal())
        .mana(P0, ManaType::Red, 1)
        .build();
    let theirs = act(&theirs, GameAction::pass(P1));
    let c = find(&theirs, "Test Immortal");
    assert!(cast_from(&theirs, P0, c, vec![], Payment::from_pool()).is_err());
    // From the graveyard.
    let s = Scenario::new()
        .card_in_graveyard(P0, immortal())
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = find(&s, "Test Immortal");
    assert!(queries::can_cast(&s, card, false, None));
    let after = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        after
            .find_on_battlefield_named(P0, "Test Immortal")
            .is_some()
    );
    // Only its owner.
    let s = Scenario::new()
        .card_in_exile(P1, immortal())
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.exile[0];
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
}

/// Rules 601.3 / 702.8a: "You may cast noncreature spells from the top of
/// your library. If you cast a spell this way, you may cast it as though it
/// had flash": only with that permission. A spell cast by another one, with
/// its own terms (paying life rather than its mana cost, 118.9), needs its
/// usual timing, and so does a card in hand.
#[test]
fn rule_601_3_as_though_it_had_flash_only_by_the_permission_that_says_so() {
    let from_top = |filter: ObjectFilter, life: bool| {
        Ability::Static(StaticAbility::MayPlay {
            filter: filter.you_own().top_of_library(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: life,
            exiled_instead_of_graveyard: false,
        })
    };
    let flashy = CardDefinition::enchantment(OracleId::new("test-flashy"), "Flashy", "{0}")
        .with_ability(from_top(
            ObjectFilter::card_in_library().not_type(CardType::Creature),
            false,
        ))
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::CastThisWayAsThoughFlash));
    let citadel = CardDefinition::enchantment(OracleId::new("test-citadel"), "Citadel", "{0}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(from_top(ObjectFilter::card_in_library(), true));
    let position = |active: PlayerId, permanents: Vec<CardDefinition>, top: OracleId| {
        let mut s = Scenario::new()
            .active_player(active)
            .turn(2)
            .library(P0, &[top.clone(), FOREST])
            .hand(P0, std::slice::from_ref(&top))
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST]);
        for p in permanents {
            s = s.permanent(P0, p);
        }
        let mut s = s.build();
        if active == P1 {
            s = act(&s, GameAction::pass(P1));
        }
        s
    };
    let life = || Payment {
        alternative: Some(AlternativeCost::LifeEqualToManaValue),
        ..Payment::default()
    };
    let cast = |s: &GameState, from_hand: bool, payment: Option<Payment>| {
        let card = if from_hand {
            s.player(P0).hand[0]
        } else {
            s.player(P0).library[0]
        };
        let lands = s.find_all_on_battlefield(P0, &FOREST);
        cast_from(
            s,
            P0,
            card,
            vec![],
            payment.unwrap_or(Payment::tap(&lands[..2])),
        )
    };
    // {1}{G}, "search your library for a basic land card".
    let both = || vec![flashy.clone(), citadel.clone()];
    let theirs = position(P1, both(), RAMPANT_GROWTH);
    assert!(cast(&theirs, false, None).is_ok());
    assert!(cast(&theirs, false, Some(life())).is_err(), "not this way");
    assert!(cast(&theirs, true, None).is_err(), "from the hand");
    assert!(
        cast(
            &position(P1, vec![citadel.clone()], RAMPANT_GROWTH),
            false,
            Some(life())
        )
        .is_err()
    );
    // A creature spell isn't cast this way at all.
    assert!(cast(&position(P1, both(), GRIZZLY_BEARS), false, None).is_err());
    let yours = position(P0, both(), RAMPANT_GROWTH);
    assert!(cast(&yours, false, None).is_ok());
    assert!(cast(&yours, false, Some(life())).is_ok());
}

// ----- Playing a card from outside the game (rules 400.11b, 601.3, 305.1)

/// "Once during each of your turns, you may play a permanent card you own
/// from outside the game or from your graveyard": a permission for each
/// place, sharing the permanent's once each turn (rule 601.3).
fn test_holodeck() -> CardDefinition {
    let permission = |zone: ObjectFilter| {
        Ability::Static(StaticAbility::MayPlay {
            filter: zone.you_own().any_type(&CardType::PERMANENT_TYPES),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::PermissionUnusedThisTurn,
            ])),
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        })
    };
    CardDefinition::artifact(OracleId::new("test-holodeck"), "Test Holodeck", "{0}")
        .with_ability(permission(ObjectFilter::card_outside_the_game()))
        .with_ability(permission(ObjectFilter::card_in_graveyard()))
}

/// "You may play a card you own from outside the game this turn."
fn test_wish() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-wish"), "Test Wish", "{0}").spell(
        vec![],
        Effect::player_gets(
            PlayerRef::Controller,
            StaticAbility::MayPlay {
                filter: ObjectFilter::card_outside_the_game(),
                cast_only: false,
                free: false,
                once_per_type: false,
                condition: Some(Condition::PermissionUnusedThisTurn),
                additional_costs: vec![],
                life_for_mana_value: false,
                exiled_instead_of_graveyard: false,
            },
        ),
    )
}

fn play_outside(s: &GameState, index: usize) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(P0, CardToPlay::outside(index)).build(),
        &ApplyFlags::NONE,
    )
}

/// Rules 400.11b / 305.1 / 305.2: with an effect allowing it, a land card
/// you own outside the game is played: it comes into the game onto the
/// battlefield, from outside the game, as your land play.
#[test]
fn rule_400_11b_a_land_is_played_from_outside_the_game() {
    let s = Scenario::new()
        .permanent(P0, test_holodeck())
        .sideboard(P0, &[FOREST, GRIZZLY_BEARS])
        .build();
    let s = play_outside(&s, 0).unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).sideboard.len(), 1, "it left the sideboard");
    assert_eq!(s.lands_played_this_turn(P0), 1);
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::ZoneChange {
            from: Zone::Outside(P0),
            to: Zone::Battlefield,
            ..
        }
    )));
}

/// Rule 601.3 / 305.1: without an effect allowing it, a card outside the
/// game can't be played; refused, it stays outside the game.
#[test]
fn rule_601_3_a_card_outside_the_game_needs_a_permission() {
    let s = Scenario::new()
        .sideboard(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .sideboard(P0, &[LIGHTNING_BOLT])
        .build();
    assert!(matches!(
        play_outside(&s, 0),
        Err(InvalidAction::WrongZone { .. })
    ));
    let bolt = GameAction::cast(P0, CardToPlay::outside(1))
        .targets(vec![Target::Player(P1)])
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&s, bolt, &ApplyFlags::NONE).is_err());
    // A sideboard index that names no card.
    assert!(play_outside(&s, 5).is_err());
    assert!(queries::playable_cards(&s, P0).cards.is_empty());
}

/// Rule 601.3: "once during each of your turns": after one card is played
/// by it, no other is this turn (from outside the game or the graveyard),
/// and none on another player's turn.
#[test]
fn rule_601_3_once_during_each_of_your_turns_from_outside_the_game() {
    let s = Scenario::new()
        .permanent(P0, test_holodeck())
        .sideboard(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = act(
        &s,
        GameAction::cast(P0, CardToPlay::outside(0))
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.stack.len(), 1);
    assert!(s.player(P0).sideboard.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        cast_from(&s, P0, cub, vec![], Payment::from_pool()),
        Err(InvalidAction::WrongZone { .. })
    ));
    // Not on an opponent's turn either.
    let theirs = Scenario::new()
        .permanent(P0, test_holodeck())
        .sideboard(P0, &[GRIZZLY_BEARS])
        .active_player(P1)
        .build();
    assert!(queries::playable_cards(&theirs, P0).cards.is_empty());
}

/// Rules 400.11b / 601.2a: "you may play a card you own from outside the
/// game this turn": a spell cast that way moves from outside the game to
/// the stack, and once it resolves it's in the game (its owner's
/// graveyard); the permission was for one card, so no other may follow.
#[test]
fn rule_400_11b_a_spell_is_cast_from_outside_the_game_once() {
    let s = Scenario::new()
        .card_in_hand(P0, test_wish())
        .sideboard(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let wish = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, wish, vec![], Payment::from_pool()).unwrap());
    let bolt = |index| {
        GameAction::cast(P0, CardToPlay::outside(index))
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build()
    };
    let s = act(&s, bolt(0));
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::ZoneChange {
            from: Zone::Outside(P0),
            to: Zone::Stack,
            ..
        }
    )));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).sideboard.len(), 1);
    assert!(apply(&s, bolt(0), &ApplyFlags::NONE).is_err());
}

/// Rule 400.11a: a player's cards outside the game are hidden from the
/// other players; a card brought in to be played and refused goes back.
#[test]
fn rule_400_11a_cards_outside_the_game_stay_hidden() {
    let s = Scenario::new()
        .permanent(P0, test_holodeck())
        .sideboard(P0, &[GRIZZLY_BEARS])
        .build();
    let view = s.view_for(P1);
    assert_ne!(view.player(P0).sideboard[0].name, "Grizzly Bears");
    assert_eq!(s.view_for(P0).player(P0).sideboard[0].name, "Grizzly Bears");
    // No mana: refused, and it's still outside the game.
    let refused = apply(
        &s,
        GameAction::cast(P0, CardToPlay::outside(0)).build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// "Cast any number of Eldrazi spells from among cards you own outside the
/// game without paying their mana costs."
fn test_spawnsire() -> CardDefinition {
    let eldrazi = ObjectFilter::card_outside_the_game().subtype("Eldrazi");
    CardDefinition::artifact(OracleId::new("test-spawnsire"), "Test Spawnsire", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::CastAnyNumber {
                what: Objects::Matching(eldrazi),
                free: true,
                max: None,
                play_lands: false,
                spells: Some(ObjectFilter::spell().subtype("Eldrazi")),
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
            },
        )
        .with_text("Cast any number of Eldrazi spells"),
    )
}

fn test_eldrazi(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{9}",
        &["Eldrazi"],
        9,
        9,
    )
}

/// Rules 608.2g / 400.11b: "cast any number of [Eldrazi] spells from among
/// cards you own outside the game": each matching card is offered, cast one
/// at a time onto the stack; when the player stops, the rest stay outside
/// the game (and the others never came in).
#[test]
fn rule_608_2g_cast_any_number_from_among_cards_outside_the_game() {
    let s = Scenario::new()
        .permanent(P0, test_spawnsire())
        .card_in_sideboard(P0, test_eldrazi("Eldrazi One"))
        .sideboard(P0, &[GRIZZLY_BEARS])
        .card_in_sideboard(P0, test_eldrazi("Eldrazi Two"))
        .build();
    let spawnsire = s.find_on_battlefield_named(P0, "Test Spawnsire").unwrap();
    let s = resolve_top(&act(&s, GameAction::activate(P0, spawnsire, 0).build()));
    let pending = queries::pending_cast(&s).expect("a cast is offered");
    assert_eq!(pending.cards.len(), 2);
    assert_eq!(pending.castable, pending.cards);
    // Hidden from the opponent while it's offered.
    let one = pending.cards[0];
    assert_eq!(s.object(one).unwrap().card.name, "Eldrazi One");
    assert!(!s.visible_to(one, P1));
    let s = act(&s, GameAction::cast(P0, one).payment(free()).build());
    // The other is offered again; stop.
    let pending = queries::pending_cast(&s).expect("offered again");
    assert_eq!(pending.cards.len(), 1);
    let s = option(&s, P0, 0);
    assert_eq!(s.stack.len(), 1);
    let names: Vec<&str> = s
        .player(P0)
        .sideboard
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"Grizzly Bears") && names.contains(&"Eldrazi Two"));
    assert!(
        s.objects
            .values()
            .all(|o| !matches!(o.zone, Zone::Outside(_)))
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Eldrazi One").is_some());
}

/// The queries offer a card outside the game exactly when `apply` takes
/// it: `playable_cards` lists it with an action naming it by its sideboard
/// index, `can_cast_from_outside` / `cast_info_from_outside` /
/// `target_options` answer for it, and `auto_payment` pays for it.
#[test]
fn queries_offer_cards_outside_the_game() {
    let s = Scenario::new()
        .card_in_hand(P0, test_wish())
        .sideboard(P0, &[FOREST, LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    assert!(
        queries::playable_cards(&s, P0)
            .cards
            .iter()
            .all(|c| c.outside.is_none())
    );
    assert!(!queries::can_cast_from_outside(&s, P0, 1, false, None));
    let wish = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, wish, vec![], Payment::from_pool()).unwrap());
    let playable = queries::playable_cards(&s, P0);
    let outside: Vec<_> = playable
        .cards
        .iter()
        .filter(|c| c.outside.is_some())
        .collect();
    assert_eq!(outside.len(), 2, "{outside:?}");
    for card in &outside {
        assert_eq!(card.zone, Zone::Outside(P0));
        assert!(
            apply(&s, card.action.clone(), &ApplyFlags::NONE).is_ok(),
            "{}",
            card.label
        );
    }
    assert!(queries::can_cast_from_outside(&s, P0, 1, false, None));
    let info = queries::cast_info_from_outside(&s, P0, 1, false).unwrap();
    assert!(!info.has_x);
    let targets =
        queries::target_options(&s, P0, &queries::TargetQuery::spell_from_outside(1)).unwrap();
    assert_eq!(targets.len(), 1);
    let bolt = GameAction::cast(P0, CardToPlay::outside(1))
        .targets(vec![Target::Player(P1)])
        .build();
    let paid = queries::auto_payment(&s, &bolt).unwrap();
    assert!(apply(&s, paid, &ApplyFlags::NONE).is_ok());
}

/// "As an additional cost to cast this spell, sacrifice an artifact or
/// creature with mana value X. You gain X life."
fn test_sacrifice_x() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-sacrifice-x"), "Test Sacrifice X", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .any_type(&[CardType::Artifact, CardType::Creature])
                .you_control()
                .mana_value_amount(Amount::X),
        )))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        )
}

/// "You may play cards you own from outside the game", on a {0} artifact
/// (itself a candidate for the sacrifice above, at X 0).
fn test_outside_door() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-outside-door"), "Test Door", "{0}").with_ability(
        Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_outside_the_game(),
        )),
    )
}

/// Rules 400.11b / 601.2b / 107.3a: a cost naming X ("sacrifice an
/// artifact or creature with mana value X") is offered for a card outside
/// the game as for the same card in hand: every permanent that pays for
/// some X, each with the X it pays for (`x_values`), and the cast naming a
/// candidate with that X is accepted; with another X it's refused.
#[test]
fn rule_601_2b_an_x_sacrifice_cost_from_outside_the_game_as_from_hand() {
    let base = || {
        Scenario::new()
            .permanent(P0, test_outside_door())
            .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN])
    };
    let outside = base().card_in_sideboard(P0, test_sacrifice_x()).build();
    let hand = base().card_in_hand(P0, test_sacrifice_x()).build();
    let door = outside.find_on_battlefield_named(P0, "Test Door").unwrap();
    let bears = outside.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(hand.find_on_battlefield_named(P0, "Test Door"), Some(door));
    assert_eq!(hand.find_on_battlefield(P0, &GRIZZLY_BEARS), Some(bears));
    let card = hand.player(P0).hand[0];
    let from_outside = queries::cast_info_from_outside(&outside, P0, 0, false).unwrap();
    let from_hand = queries::cast_info(&hand, card, false).unwrap();
    assert!(from_outside.has_x);
    assert_eq!(from_outside.costs, from_hand.costs);
    let sacrifice = &from_outside.costs[0];
    assert_eq!(sacrifice.candidates, vec![door, bears]);
    assert_eq!(sacrifice.x_values, vec![0, 2]);
    for (s, played) in [
        (&outside, CardToPlay::outside(0)),
        (&hand, CardToPlay::from(card)),
    ] {
        let cast = |id: ObjectId, x: u32| {
            let action = GameAction::cast(P0, played)
                .x(x)
                .payment(Payment {
                    additional: vec![AdditionalCost::Sacrifice(id)],
                    ..Payment::default()
                })
                .build();
            queries::auto_payment(s, &action)
                .and_then(|paid| apply(s, paid, &ApplyFlags::NONE).map_err(|e| format!("{e:?}")))
        };
        for (&id, &x) in sacrifice.candidates.iter().zip(&sacrifice.x_values) {
            let cast = cast(id, x).unwrap_or_else(|e| panic!("{id} at X {x}: {e}"));
            assert!(cast.object(id).is_none(), "{id} was sacrificed");
        }
        // Rule 107.3a: the X announced is the X the sacrifice is judged by.
        assert!(cast(door, 2).is_err());
        assert!(cast(bears, 0).is_err());
    }
}

/// "Kicker—{1}, Sacrifice an artifact. As an additional cost to cast this
/// spell, discard a card, exile a card from your graveyard and tap an
/// untapped creature you control. You gain 1 life."
fn test_many_costs() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-many-costs"), "Test Many Costs", "{R}")
        .with_ability(Ability::kicker_with(vec![
            Cost::Mana(ManaCost::parse("{1}").unwrap()),
            Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact])
                    .you_control(),
            ),
        ]))
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .with_ability(Ability::AdditionalCost(Cost::exile_cards(
            ObjectFilter::card_in_graveyard().you_own(),
            1,
        )))
        .with_ability(Ability::AdditionalCost(Cost::tap_matching(
            ObjectFilter::creature().you_control().tapped(false),
            1,
        )))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
}

/// Rules 400.11b / 601.2b / 702.33a: the cost choices of a card outside
/// the game (discard, exile from a graveyard, tap creatures, a kicker
/// cost's sacrifice) are those of the same card in hand, and the cast
/// naming their first candidates, kicked, is accepted from either.
#[test]
fn rule_601_2b_cost_choices_from_outside_the_game_as_from_hand() {
    let base = || {
        Scenario::new()
            .permanent(P0, test_outside_door())
            .battlefield(P0, &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[FOREST])
            .graveyard(P0, &[GRIZZLY_BEARS])
    };
    let outside = base().card_in_sideboard(P0, test_many_costs()).build();
    let hand = base().card_in_hand(P0, test_many_costs()).build();
    let card = *hand.player(P0).hand.last().unwrap();
    let from_outside = queries::cast_info_from_outside(&outside, P0, 0, false).unwrap();
    let from_hand = queries::cast_info(&hand, card, false).unwrap();
    // The same choices, naming the same cards (their ids differ: the card
    // in hand is an object of its own).
    let named = |s: &GameState, costs: &[queries::CostChoice]| {
        costs
            .iter()
            .map(|c| {
                let mut c = c.clone();
                let names: Vec<String> = c
                    .candidates
                    .drain(..)
                    .map(|id| s.object(id).unwrap().card.name.clone())
                    .collect();
                (c, names)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(from_outside.costs.len(), 3);
    assert_eq!(
        named(&outside, &from_outside.costs),
        named(&hand, &from_hand.costs)
    );
    assert_eq!(from_outside.kicker_costs.len(), 1);
    assert_eq!(
        named(&outside, &from_outside.kicker_costs[0]),
        named(&hand, &from_hand.kicker_costs[0])
    );
    for (s, played, info) in [
        (&outside, CardToPlay::outside(0), &from_outside),
        (&hand, CardToPlay::from(card), &from_hand),
    ] {
        let [discard, exile, tap] = [0, 1, 2].map(|i| info.costs[i].candidates[0]);
        let door = info.kicker_costs[0][0].candidates[0];
        let action = GameAction::cast(P0, played)
            .payment(Payment {
                additional: vec![
                    AdditionalCost::Kicker { times: 1 },
                    AdditionalCost::Sacrifice(door),
                    AdditionalCost::Discard(discard),
                    AdditionalCost::Exile(exile),
                    AdditionalCost::Tap(vec![tap]),
                ],
                ..Payment::default()
            })
            .build();
        let paid = queries::auto_payment(s, &action).unwrap();
        let cast = apply(s, paid, &ApplyFlags::NONE).unwrap();
        assert!(
            [door, discard, exile]
                .iter()
                .all(|id| cast.object(*id).is_none())
        );
        assert!(cast.object(tap).unwrap().tapped);
    }
}

/// Rules 607.2a, 601.3: "You may cast spells from among cards exiled with
/// this enchantment. You can't cast more than one spell this way each
/// turn" (Hedonist's Trove): the permission's condition judges the spells
/// cast this turn against the cards exiled with its source, even after the
/// first spell has resolved; a spell cast another way doesn't count.
#[test]
fn rule_601_3_one_spell_each_turn_from_among_cards_exiled_with_the_source() {
    let s = Scenario::new()
        .hand(P0, &[HEDONISTS_TROVE])
        .battlefield(P0, &[SWAMP; 7])
        .graveyard(P1, &[SHOCK, LIGHTNING_BOLT, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let mut s = cast(&s, P0, &HEDONISTS_TROVE, vec![], Payment::tap(&swamps));
    s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_top(&s);
    let shock = exiled(&s, &SHOCK);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let mountain = exiled(&s, &MOUNTAIN);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(
        cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "a second spell this way this turn"
    );
    // The land permission is separate.
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, mountain).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// Rules 400.7h / 603.7c: "you may cast target creature card in a graveyard
/// this turn. When you cast it this turn, ...": the delayed trigger is
/// about that card, and finds the spell it becomes as it's cast (a new
/// object, 400.7); casting another spell doesn't trigger it.
#[test]
fn rule_400_7h_when_you_cast_it_finds_the_spell_the_card_became() {
    let lich = CardDefinition::creature(OracleId::new("test-lich"), "Lich", "{0}", &[], 1, 1)
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::MayPlay {
                    what: Objects::Target(0),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
                Effect::Delayed {
                    at: mtg_engine::state::DelayedAt::YouNextCast(
                        ObjectFilter::spell().with(Predicate::IsTarget(0)),
                    ),
                    effect: Box::new(Effect::gain_life(3)),
                    targets: vec![],
                    this_turn: true,
                },
            ]),
        ));
    let s = Scenario::new()
        .permanent(P0, lich)
        .graveyard(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let lich = s
        .find_on_battlefield(P0, &OracleId::new("test-lich"))
        .unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, lich, 0)
            .targets(vec![Target::Object(bears)])
            .build(),
    ));
    // Another spell: no trigger.
    let s = resolve_stack(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    // The card itself, cast from the graveyard: the trigger finds the spell.
    let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// "Other players can't play lands or cast spells from their graveyards this
/// turn. You may play lands and cast spells from other players' graveyards
/// this turn as though those cards were in your graveyard" (rules 609.4,
/// 601.3, 305.1, 101.2): what would let you play a card from your graveyard
/// lets you play one from theirs, and nothing more.
#[test]
fn playing_from_another_players_graveyard_as_though_from_yours() {
    let flash_back = CardDefinition::instant(OracleId::new("test-back"), "Back", "{5}")
        .spell(vec![], Effect::gain_life(1))
        .with_ability(Ability::flashback("{0}"));
    let plain = CardDefinition::instant(OracleId::new("test-plain"), "Plain", "{0}")
        .spell(vec![], Effect::gain_life(1));
    let trance = CardDefinition::instant(OracleId::new("test-trance"), "Trance", "{0}").spell(
        vec![],
        Effect::Sequence(vec![
            Effect::GrantPlayerAbilities {
                player: PlayerRef::EachOpponent,
                abilities: vec![
                    Ability::Static(StaticAbility::cant_cast_from_by(
                        Who::You,
                        ObjectFilter::card_in_graveyard().you_own(),
                    )),
                    Ability::Static(StaticAbility::CantPlayLands {
                        players: Who::You,
                        from: Some(FilterZone::Graveyard),
                        lands: Some(ObjectFilter::card_in_graveyard().you_own()),
                    }),
                ],
                about: None,
            },
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::PlayFromOtherGraveyardsAsYours,
            ),
        ]),
    );
    let position = |crucible: bool| {
        let s = Scenario::new()
            .card_in_hand(P0, trance.clone())
            .card_in_graveyard(P1, flash_back.clone())
            .card_in_graveyard(P1, plain.clone())
            .graveyard(P1, &[FOREST])
            .battlefield(P0, &[CRUCIBLE_OF_WORLDS][..crucible as usize])
            .build();
        let card = s.find_in_hand_named(P0, "Trance").unwrap();
        let after = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        (s, after)
    };
    let (before, s) = position(false);
    let find = |name: &str| named(&s, &s.player(P1).graveyard, name).unwrap();
    let (back, plain) = (find("Back"), find("Plain"));
    let by_flashback = || pay(&[], AlternativeCost::Flashback);
    assert!(cast_from(&before, P0, back, vec![], by_flashback()).is_err());
    let cast = cast_from(&s, P0, back, vec![], by_flashback()).unwrap();
    let done = resolve_top(&cast);
    assert_eq!(done.player(P0).life, 21);
    // Rule 702.34a: exiled as any flashback spell.
    assert_eq!(done.exile.len(), 1);
    assert!(cast_from(&s, P0, plain, vec![], Payment::default()).is_err());
    let land = |s: &GameState, p| {
        let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
        apply(
            s,
            GameAction::play_land(p, forest).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        land(&s, P0).is_err(),
        "nothing lets lands be played from yours"
    );
    assert!(
        land(&position(true).1, P0).is_ok(),
        "Crucible of Worlds does"
    );
    // What the client is told agrees.
    let playable = |s: &GameState, p| {
        let mut names: Vec<String> = queries::playable_cards(s, p)
            .cards
            .into_iter()
            .filter_map(|c| s.object(c.object).map(|o| o.card.name.clone()))
            .collect();
        names.sort();
        names
    };
    assert_eq!(playable(&s, P0), ["Back"]);
    assert_eq!(playable(&position(true).1, P0), ["Back", "Forest"]);
    // The other player can't, from their own graveyard, this turn.
    let theirs = |s: &GameState| GameState {
        priority: Some(P1),
        ..s.clone()
    };
    assert!(cast_from(&theirs(&before), P1, back, vec![], by_flashback()).is_ok());
    assert!(cast_from(&theirs(&s), P1, back, vec![], by_flashback()).is_err());
    assert!(playable(&theirs(&s), P1).is_empty());
}

/// Rules 305.1 / 101.2: an effect letting a player play a land as it
/// resolves doesn't get around "you can't play lands".
#[test]
fn a_land_offered_as_a_spell_resolves_cant_be_played_by_a_player_who_cant() {
    let barren = CardDefinition::enchantment(OracleId::new("Barren"), "Barren", "{1}")
        .with_ability(Ability::Static(StaticAbility::CantPlayLands {
            players: Who::Any,
            from: None,
            lands: None,
        }));
    let s = Scenario::new()
        .permanent(P1, barren)
        .card_in_hand(P0, wish())
        .library(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Test Wish").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

/// Rules 601.3 / 603.1: "When you cast an Equipment spell this way, it gains
/// '[ability]'": only for a spell cast as that permanent's own permission
/// allows, not one from the hand; the ability stays on the permanent the
/// spell becomes (400.7a).
#[test]
fn casting_a_spell_as_the_source_allows_triggers() {
    let galea = with_static(
        "Test Galea",
        StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        },
    )
    .with_ability(Ability::triggered(
        Trigger::On(
            EventFilter::cast(Who::You, ObjectFilter::spell().subtype("Equipment"))
                .with(EventPredicate::PlayedBySourcesPermission),
        ),
        vec![],
        Effect::Continuous {
            what: Objects::Triggering,
            kind: ContinuousEffectKind::GainAbility(Box::new(Ability::when_enters(
                Effect::gain_life(3),
            ))),
            until_end_of_turn: false,
        },
    ));
    let s = Scenario::new()
        .permanent(P0, galea.clone())
        .library(P0, &[ACCORDERS_SHIELD, FOREST])
        .hand(P0, &[ACCORDERS_SHIELD])
        .build();
    let hand = s.player(P0).hand[0];
    let from_hand = cast_from(&s, P0, hand, vec![], Payment::default()).unwrap();
    assert_eq!(from_hand.stack.len(), 1);

    let top = s.player(P0).library[0];
    let s = cast_from(&s, P0, top, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &ACCORDERS_SHIELD).is_some());
    assert_eq!(s.stack.len(), 1, "the ability it gained");
    assert_eq!(resolve_top(&s).player(P0).life, 23);
}

/// Rule 609.4b: "you may spend colorless mana as though it were mana of any
/// color to cast that spell": colorless mana pays the colored part of the
/// cost, mana of another color only the generic part; what's offered to
/// play agrees.
#[test]
fn colorless_mana_spent_as_though_any_color_to_cast_an_exiled_card() {
    let castable = |mana: &[(ManaType, u32)], allowed: bool| {
        let mut sc = Scenario::new().exile(P0, &[BEAR_CUB]);
        for (kind, n) in mana {
            sc = sc.mana(P0, *kind, *n);
        }
        let mut s = sc.build();
        let cub = exiled(&s, &BEAR_CUB);
        permission(&mut s, cub, |p| p.colorless_as_any_color = allowed);
        let cast = cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_ok();
        assert_eq!(cast, queries::can_cast(&s, cub, false, None), "{mana:?}");
        cast
    };
    use ManaType::{Colorless, Red};
    assert!(castable(&[(Colorless, 2)], true));
    assert!(castable(&[(Colorless, 1), (Red, 1)], true));
    assert!(!castable(&[(Red, 2)], true));
    assert!(!castable(&[(Colorless, 2)], false));
}

/// Rules 400.7a / 112.1: "if that spell would be put into your graveyard,
/// exile it instead" is about the spell, not the permanent it becomes.
#[test]
fn exiled_instead_ends_with_the_permanent_spell() {
    let recast = CardDefinition::sorcery(OracleId::new("test-recast"), "Recast", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::may_cast(Objects::Target(0), true).exiled_instead_of_graveyard(),
    );
    let destroy = CardDefinition::instant(OracleId::new("test-destroy"), "Destroy", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .graveyard(P0, &[SOL_RING])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .card_in_hand(P0, recast)
        .card_in_hand(P0, destroy)
        .build();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let hand = |s: &GameState, name: &str| s.find_in_hand_named(P0, name).unwrap();
    let play = |s: &GameState, name: &str, at: ObjectId| {
        let at = vec![Target::Object(at)];
        resolve_top(&cast_from(s, P0, hand(s, name), at, Payment::from_pool()).unwrap())
    };
    let s = play(&s, "Recast", ring);
    let s = cast_from(&s, P0, ring, vec![], free()).unwrap();

    let countered = act(&s, GameAction::pass(P0));
    let countered = resolve_top(&cast(
        &countered,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell_at(&countered, 0))],
        Payment::from_pool(),
    ));
    assert!(countered.find_in_graveyard(P0, &SOL_RING).is_none());
    assert_eq!(countered.exile.len(), 1);

    let s = resolve_stack(&s);
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = play(&s, "Destroy", ring);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// Rules 108.3 / 601.2i: a spell cast earlier this turn is remembered with
/// its owner: "the number of spells you've cast this turn that you don't
/// own".
#[test]
fn spells_cast_this_turn_are_remembered_with_their_owner() {
    let theirs = CardDefinition::enchantment(OracleId::new("test-theirs"), "Theirs", "{0}")
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent),
            cast_only: false,
            free: true,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }));
    let s = Scenario::new()
        .permanent(P0, theirs)
        .hand(P0, &[ORNITHOPTER])
        .hand(P1, &[ORNITHOPTER])
        .build();
    let cast = |s: &GameState, owner, alternative| {
        let card = s.find_in_hand(owner, &ORNITHOPTER).unwrap();
        let payment = Payment {
            alternative,
            ..Payment::default()
        };
        resolve_stack(&cast_from(s, P0, card, vec![], payment).unwrap())
    };
    let count = |s: &GameState| {
        let of = |whose| {
            Amount::count_this_turn(EventFilter::cast(
                Who::You,
                ObjectFilter::spell().owned_by(whose),
            ))
        };
        [ControllerFilter::You, ControllerFilter::Opponent]
            .map(|whose| s.evaluate_amount(&of(whose), P0, None))
    };
    let s = cast(&s, P0, None);
    assert_eq!(count(&s), [1, 0]);
    let s = cast(&s, P1, Some(AlternativeCost::WithoutPayingManaCost));
    assert_eq!(count(&s), [1, 1]);
}

/// Rule 601.2a: a spell cast from an opponent's hand is cast from somewhere
/// other than your hand.
#[test]
fn an_opponents_hand_isnt_your_hand() {
    let gains =
        |id: &str, spells: ObjectFilter, n: i32| {
            CardDefinition::enchantment(OracleId::new(id), id, "{0}").with_ability(
                Ability::triggered(Trigger::you_cast(spells), vec![], Effect::gain_life(n)),
            )
        };
    let theirs = CardDefinition::enchantment(OracleId::new("test-theirs"), "Theirs", "{0}")
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent),
            cast_only: false,
            free: true,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }));
    let life = |owner: PlayerId| {
        let s = Scenario::new()
            .permanent(P0, theirs.clone())
            .permanent(
                P0,
                gains("Yours", ObjectFilter::spell().cast_from_hand(), 1),
            )
            .permanent(
                P0,
                gains("Elsewhere", ObjectFilter::spell().not_cast_from_hand(), 10),
            )
            .hand(owner, &[ORNITHOPTER])
            .build();
        let card = s.find_in_hand(owner, &ORNITHOPTER).unwrap();
        // Rule 118.9: from theirs only for free, as the permission says.
        let payment = Payment {
            alternative: (owner == P1).then_some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        };
        let s = cast_from(&s, P0, card, vec![], payment).unwrap();
        resolve_stack(&s).player(P0).life - 20
    };
    assert_eq!((life(P0), life(P1)), (1, 10));
}

/// Rules 603.7c / 400.7h: "exile those cards. You may play those cards this
/// turn. Whenever you cast a spell this way, ...": a card that was in exile
/// is found as the spell it became, though it's no longer in exile.
#[test]
fn rule_400_7h_the_spells_that_cards_named_in_exile_became() {
    let theft = CardDefinition::sorcery(OracleId::new("test-theft"), "Theft", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().you_own(),
            ))
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
            Effect::delayed(
                mtg_engine::state::DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().became(Objects::named("exiled")),
                ))),
                Effect::gain_life(3),
            ),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, theft)
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Theft").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    // Another spell isn't one of them.
    let s = resolve_stack(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
    for card in [BEAR_CUB, GRIZZLY_BEARS] {
        let card = exiled(&s, &card);
        let s = resolve_stack(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).life, 23, "each on its own");
    }
}

/// Rules 611.2a / 511.2: "until end of combat on your next turn, you may
/// play that card": through this turn, the opponent's, and yours until its
/// combat phase ends; a next turn without a combat phase ends it too.
#[test]
fn a_permission_until_end_of_combat_on_your_next_turn() {
    let s = Scenario::new()
        .permanent(
            P0,
            exile_granter(
                PlayUntil::EndOfCombatOnYourNextTurn,
                true,
                PlayTerms::default(),
            ),
        )
        .exile(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let granter = s.find_on_battlefield_named(P0, "Test Granter").unwrap();
    let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let at = |s: &GameState, turn: u32, step: Step| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == step && s.priority == Some(P0)
        })
    };
    let may = |s: &GameState| cast_from(s, P0, bolt, vec![Target::Player(P1)], free()).is_ok();
    let now = s.turn.number;
    assert!(may(&s));
    let s = at(&s, now, Step::PostcombatMain);
    assert!(may(&s), "this turn's combat isn't your next turn's");
    let s = at(&s, now + 1, Step::PostcombatMain);
    assert!(may(&s), "the opponent's turn");
    let s = at(&s, now + 2, Step::PrecombatMain);
    assert!(may(&s));
    let s = at(&s, now + 2, Step::EndOfCombat);
    assert!(may(&s), "during the end of combat step");
    let s = at(&s, now + 2, Step::PostcombatMain);
    assert!(!may(&s));
    assert!(s.play_permissions.is_empty());
}

/// Rules 702.143c-d: an effect makes a card in exile foretold: its owner
/// may look at it and cast it for a foretell cost it has once this turn has
/// ended; one without a foretell cost can't be cast that way. Nobody
/// foretold it, so "whenever you foretell a card" doesn't trigger.
#[test]
fn rule_702_143d_a_card_becomes_foretold() {
    let send = CardDefinition::instant(OracleId::new("test-send"), "Send Ahead", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ExileFaceDown(Objects::Matching(ObjectFilter::creature())).named("exiled"),
            Effect::BecomeForetold(Objects::named("exiled")),
        ]),
    );
    let soldier = CardDefinition::creature(
        OracleId::new("test-soldier"),
        "Test Soldier",
        "{4}{G}{G}",
        &["Soldier"],
        6,
        6,
    )
    .with_ability(Ability::foretell("{1}{R}"));
    let watcher = CardDefinition::enchantment(OracleId::new("test-seer"), "Test Seer", "{1}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Foretold)),
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P0, soldier)
        .permanent(P0, watcher)
        .card_in_hand(P0, send)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Send Ahead").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(s.stack.is_empty(), "nobody foretold them");
    let soldier = named(&s, &s.exile, "Test Soldier").unwrap();
    let bear = exiled(&s, &BEAR_CUB);
    assert!(s.object(soldier).unwrap().face_down && s.object(bear).unwrap().face_down);
    assert!(s.visible_to(soldier, P0) && !s.visible_to(soldier, P1));
    assert!(s.visible_to(bear, P1) && !s.visible_to(bear, P0));
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let payment = || pay(&mountains, AlternativeCost::Foretell);
    let main2 = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(cast_from(&main2, P0, soldier, vec![], payment()).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(cast_from(&s, P1, bear, vec![], pay(&[], AlternativeCost::Foretell)).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let info = queries::cast_info(&s, soldier, false);
    assert!(
        serde_json::to_string(&info).unwrap().contains("Foretell"),
        "offered to its owner"
    );
    let s = resolve_top(&cast_from(&s, P0, soldier, vec![], payment()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Test Soldier").is_some());
}

/// Rule 611.2a: "during your next turn, you may cast that card": neither
/// this turn nor the opponent's, whichever of them it resolves in, and not
/// after that turn.
#[test]
fn a_permission_during_your_next_turn() {
    for resolves_in in [P0, P1] {
        let s = Scenario::new()
            .active_player(resolves_in)
            .turn(2)
            .permanent(
                P0,
                exile_granter(PlayUntil::DuringYourNextTurn, true, PlayTerms::default()),
            )
            .exile(P0, &[LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| s.priority == Some(P0));
        let granter = s.find_on_battlefield_named(P0, "Test Granter").unwrap();
        let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
        let bolt = |s: &GameState| {
            let bolt = exiled(s, &LIGHTNING_BOLT);
            let castable = queries::can_cast(s, bolt, false, None);
            let cast = cast_from(s, P0, bolt, vec![Target::Player(P1)], free()).is_ok();
            assert_eq!(castable, cast);
            cast
        };
        let turn = s.turn.number;
        let mut s = advance_until(&s, |s| s.priority == Some(P0));
        let mut allowed = vec![];
        while s.turn.number < turn + 5 {
            if bolt(&s) && allowed.last() != Some(&s.turn.number) {
                allowed.push(s.turn.number);
            }
            let (now, step) = (s.turn.number, s.turn.step);
            s = advance_until(&s, |s| {
                s.priority == Some(P0) && (s.turn.number, s.turn.step) != (now, step)
            });
        }
        let next = turn + if resolves_in == P0 { 2 } else { 1 };
        assert_eq!(allowed, [next], "resolving in {resolves_in:?}'s turn");
    }
}

/// Rules 702.143d / 118.9a: a card an effect makes foretold and gives a
/// foretell cost may be cast for that one or for its own.
#[test]
fn rule_702_143d_a_foretold_card_with_two_foretell_costs() {
    let send = CardDefinition::instant(OracleId::new("test-send"), "Send Ahead", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ExileFaceDown(Objects::Matching(ObjectFilter::creature())).named("exiled"),
            Effect::BecomeForetold(Objects::named("exiled")),
            Effect::GiveForetellCost {
                what: Objects::named("exiled"),
                cost: KeywordCost::ItsManaCostLess(2),
            },
        ]),
    );
    let creature = |name: &str| {
        CardDefinition::creature(OracleId::new(name), name, "{4}{R}", &["Soldier"], 6, 6)
    };
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 3])
        .permanent(
            P0,
            creature("Own Cost").with_ability(Ability::foretell("{R}")),
        )
        .permanent(P0, creature("Given Cost"))
        .card_in_hand(P0, send)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Send Ahead").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let options = |name: &str| {
        let card = named(&s, &s.exile, name).unwrap();
        let info = queries::cast_info(&s, card, false).unwrap();
        let options = info.keyword_costs.into_iter();
        let options = options.filter(|k| k.alternative == AlternativeCost::Foretell);
        (
            card,
            options.map(|k| (k.cost, k.instance)).collect::<Vec<_>>(),
        )
    };
    let (given, offered) = options("Given Cost");
    assert_eq!(offered, [("{2}{R}".to_string(), None)]);
    assert!(
        cast_from(
            &s,
            P0,
            given,
            vec![],
            pay(&mountains, AlternativeCost::Foretell)
        )
        .is_ok()
    );
    let (own, offered) = options("Own Cost");
    assert_eq!(
        offered,
        [
            ("{2}{R}".to_string(), Some(0)),
            ("{R}".to_string(), Some(1))
        ]
    );
    let paid = |lands: &[ObjectId], instance| Payment {
        alternative_instance: instance,
        ..pay(lands, AlternativeCost::Foretell)
    };
    assert!(cast_from(&s, P0, own, vec![], paid(&mountains, Some(0))).is_ok());
    assert!(cast_from(&s, P0, own, vec![], paid(&mountains[..1], None)).is_err());
    assert!(cast_from(&s, P0, own, vec![], paid(&mountains[..1], Some(1))).is_ok());
    assert!(cast_from(&s, P0, own, vec![], paid(&mountains, Some(2))).is_err());
    // With one Mountain only the {R} one can be paid, and it's found.
    let mut poor = s.clone();
    for land in &mountains[1..] {
        poor.objects.get_mut(land).unwrap().tapped = true;
    }
    assert!(queries::can_cast(&poor, own, false, None));
    assert!(!queries::can_cast(&poor, given, false, None));
}

/// Rules 702.143c / 118.7a: "the first card you foretell each turn costs {0}
/// to foretell": the second costs {2}, and the next turn has a first again.
#[test]
fn the_first_card_foretold_each_turn_is_free() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-seer"), "Test Seer", "{1}")
        .with_ability(Ability::Static(StaticAbility::Foretelling {
            costs_less: 0,
            any_turn: false,
            first_free: true,
        }));
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN; 2])
        .permanent(P0, watcher)
        .card_in_hand(P0, test_foretell())
        .card_in_hand(P0, test_foretell())
        .card_in_hand(P0, test_foretell())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let foretell = |s: &GameState, payment| {
        let card = s.find_in_hand_named(P0, "Test Foretell").unwrap();
        let info = queries::cast_info(s, card, false).unwrap();
        let foretell = GameAction::Foretell {
            player: P0,
            card,
            payment,
        };
        (
            info.foretell_action.unwrap(),
            apply(s, foretell, &ApplyFlags::NONE),
        )
    };
    let (cost, s) = foretell(&s, Payment::default());
    assert_eq!(cost, "{0}");
    let s = s.unwrap();
    let (cost, free) = foretell(&s, Payment::default());
    assert_eq!(cost, "{2}");
    assert!(free.is_err());
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = foretell(&s, Payment::tap(&mountains)).1.unwrap();
    assert_eq!(s.exile.len(), 2);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(foretell(&s, Payment::default()).1.is_ok());
}

/// Rules 601.2f / 118.7a / 611.2c: "until end of turn, you may play cards
/// exiled with this. Spells you cast this way cost {2} less to cast": only
/// generic mana, only for spells cast by that permission, once however many
/// such effects there are, for cards exiled with it later too, and even once
/// the permanent is gone.
#[test]
fn spells_cast_by_a_permission_cost_less() {
    let deck = CardDefinition::artifact(OracleId::new("test-arcana"), "Arcana", "{2}")
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(1.into()),
            }),
        ))
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::may_play(
                    ObjectFilter::card_in_exile().exiled_with_source(),
                )),
                Ability::Static(StaticAbility::PlayedThisWayCostsLess(2)),
            ]),
        ))
        .with_ability(Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, deck)
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[HILL_GIANT, BEAR_CUB, FOREST])
        .build();
    let source = s.find_on_battlefield_named(P0, "Arcana").unwrap();
    let use_it = |s: &GameState, i| {
        resolve_top(&activate(s, P0, source, i, vec![], Payment::default()).unwrap())
    };
    let with = |s: &GameState, mana: &[(ManaType, u32)]| {
        let mut s = s.clone();
        for (kind, n) in mana {
            s.players[0].mana_pool.add(*kind, *n);
        }
        s
    };
    let cast = |s: &GameState, card| cast_from(s, P0, card, vec![], Payment::from_pool());
    use ManaType::{Colorless, Green, Red};

    let s = use_it(&s, 0);
    let giant = exiled(&s, &HILL_GIANT);
    let plenty = [(Red, 4), (Green, 4)];
    assert!(
        cast(&with(&s, &plenty), giant).is_err(),
        "no permission yet"
    );
    let s = use_it(&s, 1);
    let twice = use_it(&s, 1);
    for s in [&s, &twice] {
        assert!(cast(&with(s, &[(Red, 1)]), giant).is_err(), "not four less");
        let ok = cast(&with(s, &[(Red, 1), (Colorless, 1)]), giant).unwrap();
        assert_eq!(ok.stack.len(), 1, "3R is 1R");
        assert!(
            cast(&with(s, &[(Colorless, 4)]), giant).is_err(),
            "the red stays"
        );
        let in_hand = s.find_in_hand(P0, &HILL_GIANT).unwrap();
        assert!(
            cast(&with(s, &[(Red, 3)]), in_hand).is_err(),
            "not from hand"
        );
    }
    // {1}{G} is {G}, for a card exiled with it afterwards, and once it's gone.
    let later = use_it(&use_it(&s, 0), 2);
    let cub = exiled(&later, &BEAR_CUB);
    assert!(cast(&with(&later, &[(Green, 1)]), cub).is_ok());
    assert!(cast(&with(&later, &[(Red, 1)]), cub).is_err());
    // The next turn it's over.
    let next = advance_until(&later, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(cast(&with(&next, &plenty), cub).is_err());
}

/// Rules 601.3 / 113.6b: "you may cast this card from the command zone": only
/// its owner may; it was cast from there ("for each time you've cast [it]
/// from the command zone this game", 903.8), as one cast from a hand wasn't.
#[test]
fn a_card_that_may_be_cast_from_the_command_zone() {
    let general = CardDefinition::creature(
        OracleId::new("test-field-general"),
        "Test Field General",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::may_cast_this_from(FilterZone::Command));
    let count = |s: &GameState| {
        let cast = Amount::CountEvents {
            event: mtg_engine::event::EventFilter::cast(Who::You, ObjectFilter::spell())
                .from(FilterZone::Command),
            window: mtg_engine::event::Window::ThisGame,
        };
        s.evaluate_amount(&cast, P0, None)
    };
    let s = Scenario::new()
        .card_in_command_zone(P0, general.clone())
        .card_in_command_zone(P1, general.clone())
        .card_in_hand(P0, general)
        .build();
    let of = |owner: PlayerId| {
        s.objects
            .values()
            .find(|o| o.owner == owner && s.card_in_command_zone(o.id))
            .unwrap()
            .id
    };
    let cast = |s: &GameState, card| cast_from(s, P0, card, vec![], Payment::default());
    assert!(cast(&s, of(P1)).is_err(), "not its owner");
    let in_hand = s.find_in_hand_named(P0, "Test Field General").unwrap();
    let from_hand = resolve_top(&cast(&s, in_hand).unwrap());
    assert_eq!(count(&from_hand), 0);
    let s = resolve_top(&cast(&from_hand, of(P0)).unwrap());
    assert_eq!(count(&s), 1);
    assert_eq!(s.permanents().filter(|o| o.owner == P0).count(), 2);
}

/// Rule 601.2a: "from their hand" is the caster's own hand: a card another
/// player casts from its owner's hand is cast from somewhere else, both as
/// it's being cast ("can't cast spells from anywhere other than their
/// hands") and for the spell it is then.
#[test]
fn a_spell_cast_from_another_players_hand_isnt_cast_from_your_hand() {
    let warden = |spells: ObjectFilter| {
        with_static(
            "Warden",
            StaticAbility::CantCast {
                spells,
                casters: Who::Opponent,
            },
        )
    };
    let shaman = CardDefinition::sorcery(OracleId::new("test-shaman"), "Shaman", "{0}").spell(
        vec![],
        Effect::cast_any_number(
            Objects::Matching(ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent)),
            true,
        ),
    );
    let casting = |wardens: Vec<CardDefinition>| {
        let mut board = Scenario::new()
            .card_in_hand(P0, shaman.clone())
            .hand(P1, &[SHOCK]);
        for w in wardens {
            board = board.permanent(P1, w);
        }
        let s = board.build();
        let shaman = s.find_in_hand_named(P0, "Shaman").unwrap();
        let s = resolve_top(&cast_from(&s, P0, shaman, vec![], Payment::default()).unwrap());
        let shock = s.find_in_hand(P1, &SHOCK).unwrap();
        cast_from(&s, P0, shock, vec![Target::Player(P1)], free())
    };
    let s = casting(vec![]).unwrap();
    let spell = s.object(s.stack[0].source_object()).unwrap();
    assert!(!spell.cast_from_hand);
    assert_eq!(spell.cast_from_zone, Some(Zone::Hand(P1)));
    let instants = || ObjectFilter::spell().with_type(CardType::Instant);
    let from_hand = instants().cast_from_hand();
    assert!(casting(vec![warden(from_hand)]).is_ok());
    let elsewhere = instants().not_cast_from_hand();
    assert!(casting(vec![warden(elsewhere)]).is_err());
}

/// Rules 601.3b / 202.3e: a permission limited by a computed mana value, or
/// by whether it's even, judges the X chosen too, wherever it's written:
/// Fireball is {X}{R}.
#[test]
fn a_permission_with_a_computed_mana_value_judges_the_x_chosen() {
    let may_cast = |filter: ObjectFilter| {
        with_static(
            "Small Top",
            StaticAbility::MayPlay {
                exiled_instead_of_graveyard: false,
                filter,
                cast_only: true,
                free: false,
                once_per_type: false,
                condition: None,
                additional_costs: vec![],
                life_for_mana_value: false,
            },
        )
    };
    let top = || {
        ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
    };
    // The lands P0 controls: three.
    let lands = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::Count,
    };
    let castable = |filter: ObjectFilter| -> Vec<u32> {
        let s = Scenario::new()
            .permanent(P0, may_cast(filter))
            .library(P0, &[FIREBALL])
            .battlefield(P0, &[FOREST; 3])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let fireball = s.player(P0).library[0];
        (0..=5)
            .filter(|x| {
                let cast = GameAction::cast(P0, fireball)
                    .targets(vec![Target::Player(P1)])
                    .x(*x)
                    .payment(Payment::from_pool())
                    .build();
                apply(&s, cast, &ApplyFlags::NONE).is_ok()
            })
            .collect()
    };
    assert_eq!(castable(top().max_mana_value_amount(lands())), [0, 1, 2]);
    assert_eq!(castable(top().mana_value_amount(lands())), [2]);
    assert_eq!(castable(top().even_mana_value()), [1, 3, 5]);
    let either = top().any_of(vec![
        ObjectFilter::card_in_library().mana_value(5),
        ObjectFilter::card_in_library().max_mana_value_amount(lands()),
    ]);
    assert_eq!(castable(either), [0, 1, 2, 4]);
}

/// Rule 611.2a: "until that player's next end step, they may play that
/// card": the permission ends as the end step of the player who may play it
/// begins, not as the effect's controller's does.
#[test]
fn a_permission_until_that_players_next_end_step() {
    let mut s = Scenario::new()
        .exile(P1, &[BEAR_CUB])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bears = exiled(&s, &BEAR_CUB);
    permission(&mut s, bears, |p| {
        p.player = P1;
        p.until = PlayUntil::ThatPlayersNextEndStep;
        p.granted_by = Some(P0);
    });
    let mut g = Game { s };
    g.advance_to(2, Step::PostcombatMain);
    assert_eq!(g.s.play_permissions.len(), 1, "past P0's end step");
    g.advance_to(2, Step::End);
    assert!(
        g.s.play_permissions.is_empty(),
        "ended as P1's end step began"
    );
}

/// Rule 609.4b: "each player may ... and mana of any type can be spent to
/// cast it", from one player's permanent, covers the other player's spells.
#[test]
fn mana_of_any_type_for_every_players_spells() {
    let spells = || ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature);
    for (spells, anyone) in [(spells().for_any_player(), true), (spells(), false)] {
        for ability in [
            StaticAbility::AnyManaForSpells {
                spells: spells.clone(),
            },
            StaticAbility::AnyColorForSpells {
                spells: spells.clone(),
            },
        ] {
            let s = Scenario::new()
                .permanent(
                    P1,
                    CardDefinition::enchantment(OracleId::new("test-any"), "Test Any", "{0}")
                        .with_ability(Ability::Static(ability)),
                )
                .hand(P0, &[BEAR_CUB])
                .mana(P0, ManaType::Red, 2)
                .build();
            let bears = s.find_in_hand(P0, &BEAR_CUB).unwrap();
            let cast = cast_from(&s, P0, bears, vec![], Payment::from_pool());
            assert_eq!(cast.is_ok(), anyone);
        }
    }
}

/// Rule 608.2g: a card no longer offered once a spell was cast (the total
/// left is less than its mana value) can't be cast later either: the
/// permission lasts only while the ability resolves.
#[test]
fn a_card_no_longer_offered_among_any_number_cant_be_cast() {
    let feast = CardDefinition::sorcery(OracleId::new("test-feast"), "Feast", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(3)),
            })
            .named("exiled"),
            Effect::cast_any_number(Objects::named("exiled"), true)
                .total_mana_value_at_most(Amount::Fixed(5)),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, feast)
        .library(P0, &[LAVA_AXE, LIGHTNING_BOLT, LIGHTNING_STRIKE])
        .build();
    let card = s.find_in_hand_named(P0, "Feast").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let at = |s: &GameState, card: &OracleId| {
        cast_from(s, P0, exiled(s, card), vec![Target::Player(P1)], free())
    };
    assert!(at(&s, &LIGHTNING_BOLT).is_ok());
    let s = at(&s, &LAVA_AXE).unwrap();
    assert!(s.pending.is_none(), "nothing left costs 0");
    assert!(at(&s, &LIGHTNING_BOLT).is_err());
    assert!(at(&resolve_stack(&s), &LIGHTNING_BOLT).is_err());
}

/// Rules 608.2g / 701.18b: "you may play one of them": a land played is that
/// one, so nothing else is offered.
#[test]
fn playing_a_land_counts_toward_how_many_may_be_played() {
    let dig = CardDefinition::sorcery(OracleId::new("test-dig"), "Test Dig", "{0}").spell(
        vec![],
        Effect::cast_any_number(
            Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            true,
        )
        .cast_up_to(1)
        .playing_lands(),
    );
    let s = Scenario::new()
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
        .card_in_hand(P0, dig)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-dig"),
        vec![],
        Payment::default(),
    ));
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.pending.is_none(), "one of them: {:?}", s.pending);
}

/// Rules 601.3 / 305.1: "Once each turn, you may play [a card] from the top of
/// your library. When you do, ...": only a card this permission let be
/// played, a land or a spell; not one played from hand, nor one another
/// permission lets be played.
#[test]
fn a_trigger_on_using_the_sources_own_permission() {
    let from_top = |once: bool| {
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: once.then_some(Condition::PermissionUnusedThisTurn),
            additional_costs: vec![],
            life_for_mana_value: false,
        })
    };
    let fourth = CardDefinition::enchantment(OracleId::new("test-fourth"), "Fourth", "{0}")
        .with_ability(from_top(true))
        .with_ability(Ability::triggered(
            Trigger::plays_with_its_permission(),
            vec![],
            Effect::gain_life(1),
        ));
    let sight = CardDefinition::enchantment(OracleId::new("test-sight"), "Sight", "{0}")
        .with_ability(from_top(false));
    let base = || {
        Scenario::new()
            .permanent(P0, fourth.clone())
            .hand(P0, &[FOREST, BEAR_CUB])
            .mana(P0, ManaType::Green, 4)
    };
    let life = |s: &GameState| resolve_stack(s).player(P0).life;
    let top = |s: &GameState| s.player(P0).library[0];
    let cast_top = |s: &GameState| cast_from(s, P0, top(s), vec![], Payment::from_pool());
    // A spell, then no other this turn.
    let s = base().library(P0, &[BEAR_CUB, BEAR_CUB]).build();
    let s = resolve_stack(&cast_top(&s).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(cast_top(&s).is_err(), "once each turn");
    let hand = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = cast_from(&s, P0, hand, vec![], Payment::from_pool()).unwrap();
    assert_eq!(life(&s), 21, "from hand");
    // A land.
    let s = base().library(P0, &[FOREST]).build();
    assert_eq!(life(&play_land(&s, P0, &FOREST)), 20, "from hand");
    let s = act(&s, GameAction::play_land(P0, top(&s)).build());
    assert_eq!(life(&s), 21);
    // Another permanent's permission.
    let s = base().permanent(P0, sight).library(P0, &[BEAR_CUB]).build();
    assert_eq!(life(&cast_top(&s).unwrap()), 20);
}

fn permanent_named(s: &GameState, name: &str) -> ObjectId {
    s.permanents().find(|o| o.card.name == name).unwrap().id
}

/// "[Once each turn,] you may play [cards] from the top of your library."
fn plays_from_top(id: &'static str, name: &'static str, once: bool) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(id), name, "{0}").with_ability(Ability::Static(
        StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: once.then_some(Condition::PermissionUnusedThisTurn),
            additional_costs: vec![],
            life_for_mana_value: false,
        },
    ))
}

/// Rule 601.3: with several effects each letting them play a card, the
/// player names the one they play it by, a spell or a land; with none
/// named, one without a limit is used.
#[test]
fn the_player_names_the_permission_they_play_a_card_by() {
    let fourth =
        plays_from_top("test-named-fourth", "Fourth", true).with_ability(Ability::triggered(
            Trigger::plays_with_its_permission(),
            vec![],
            Effect::gain_life(1),
        ));
    let sight = plays_from_top("test-named-sight", "Sight", false);
    let top = |s: &GameState| s.player(P0).library[0];
    let life = |s: &GameState| resolve_stack(s).player(P0).life;
    let by = |s: &GameState, source: ObjectId| {
        let id = top(s);
        let action = if s.object(id).unwrap().card.is_land() {
            GameAction::play_land(P0, id).permission(source).build()
        } else {
            GameAction::cast(P0, id)
                .payment(Payment::from_pool())
                .permission(source)
                .build()
        };
        apply(s, action, &ApplyFlags::NONE)
    };
    for card in [BEAR_CUB, FOREST] {
        let s = Scenario::new()
            .permanent(P0, fourth.clone())
            .permanent(P0, sight.clone())
            .hand(P0, &[FOREST])
            .library(P0, &[card.clone(), BEAR_CUB])
            .mana(P0, ManaType::Green, 4)
            .build();
        let fourth = permanent_named(&s, "Fourth");
        let sight = permanent_named(&s, "Sight");
        let used = resolve_stack(&by(&s, fourth).unwrap());
        assert_eq!(used.player(P0).life, 21);
        assert!(by(&used, fourth).is_err(), "once each turn");
        assert_eq!(life(&by(&used, sight).unwrap()), 21);
        let kept = resolve_stack(&by(&s, sight).unwrap());
        assert_eq!(kept.player(P0).life, 20);
        assert_eq!(life(&by(&kept, fourth).unwrap()), 21, "still unused");
        // Nothing of the forest's in hand lets the card be played.
        let hand = s.find_in_hand(P0, &FOREST).unwrap();
        for other in [hand, top(&s)] {
            assert!(by(&s, other).is_err(), "not a permission for it");
        }
        // Nor does a permission for the top card let one in hand be played.
        assert!(
            apply(
                &s,
                GameAction::play_land(P0, hand).permission(sight).build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
}

/// Rules 601.3 / 400.7i: only the named permission's terms apply: a land
/// two resolved effects each let be played enters tapped by the one that
/// says so, and a spell costs {2} more by the one that says so.
#[test]
fn only_the_named_permissions_terms_apply() {
    let grant = |source: ObjectId, card: ObjectId, worse: bool| {
        move |s: &mut GameState| {
            permission(s, card, |p| {
                p.source = Some(source);
                p.lands_enter_tapped = worse;
                p.extra_generic = if worse { 2 } else { 0 };
            })
        }
    };
    let start = |card: &OracleId| {
        let mut s = Scenario::new()
            .battlefield(P0, &[GIANT_SPIDER, HILL_GIANT])
            .exile(P0, std::slice::from_ref(card))
            .mana(P0, ManaType::Green, 2)
            .build();
        let id = s.exile[0];
        let spider = bf(&s, P0, &GIANT_SPIDER);
        let giant = bf(&s, P0, &HILL_GIANT);
        grant(spider, id, true)(&mut s);
        grant(giant, id, false)(&mut s);
        (s, id, spider, giant)
    };
    let (s, id, spider, giant) = start(&FOREST);
    for (source, tapped) in [(spider, true), (giant, false)] {
        let s = act(&s, GameAction::play_land(P0, id).permission(source).build());
        let land = bf(&s, P0, &FOREST);
        assert_eq!(s.object(land).unwrap().tapped, tapped);
        assert!(s.play_permissions.is_empty());
    }
    let (s, id, spider, giant) = start(&BEAR_CUB);
    let cast = |source| {
        let action = GameAction::cast(P0, id)
            .payment(Payment::from_pool())
            .permission(source)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(cast(spider).is_err(), "{{2}} more");
    let cast = cast(giant).unwrap();
    assert_eq!(cast.stack.len(), 1);
    // The payment found for it is by the named one's terms, too.
    let paying = GameAction::cast(P0, id).permission(giant).build();
    let paid = mtg_engine_core::queries::auto_payment(&s, &paying).unwrap();
    act(&s, paid);
}

/// Rule 601.3: the queries list the permissions there are to choose from,
/// each with what playing the card by it asks for, in words; only when
/// there's a choice that matters.
#[test]
fn queries_list_the_permissions_a_card_may_be_played_by() {
    use mtg_engine_core::queries::{cast_info, playable_lands};
    let fourth = plays_from_top("test-listed-fourth", "Fourth", true);
    let sight = plays_from_top("test-listed-sight", "Sight", false);
    let start = |permanents: &[&CardDefinition], card: OracleId| {
        let mut b = Scenario::new();
        for p in permanents {
            b = b.permanent(P0, (*p).clone());
        }
        b.library(P0, &[card]).mana(P0, ManaType::Green, 2).build()
    };
    let top = |s: &GameState| s.player(P0).library[0];
    // A spell.
    let s = start(&[&fourth, &sight], BEAR_CUB);
    let info = cast_info(&s, top(&s), false).unwrap();
    let listed: Vec<_> = info
        .permissions
        .iter()
        .map(|p| (p.source, p.label.as_str(), p.castable))
        .collect();
    assert_eq!(
        listed,
        [
            (permanent_named(&s, "Fourth"), "Fourth", true),
            (permanent_named(&s, "Sight"), "Sight", true),
        ]
    );
    assert!(
        info.permissions
            .iter()
            .all(|p| p.info.permissions.is_empty())
    );
    assert_eq!(
        info.labels.permissions.as_deref(),
        Some("Choose the effect that lets you play it")
    );
    // A land, with the action that plays it.
    let s = start(&[&fourth, &sight], FOREST);
    let lands = playable_lands(&s, P0).cards;
    let [land] = lands.as_slice() else {
        panic!("one land: {lands:?}");
    };
    let choices = land.permissions.as_ref().unwrap();
    assert_eq!(choices.prompt, "Choose the effect that lets you play it");
    let labels: Vec<_> = choices.options.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["Fourth", "Sight"]);
    for p in &choices.options {
        let after = act(&s, p.action.clone());
        let used = after.object(p.source).unwrap().permission_used_this_turn;
        assert_eq!(used, p.label == "Fourth");
    }
    // Nothing to choose: one, or several alike in everything.
    for permanents in [vec![&fourth], vec![&sight, &sight]] {
        let s = start(&permanents, BEAR_CUB);
        let info = cast_info(&s, top(&s), false).unwrap();
        assert!(info.permissions.is_empty() && info.labels.permissions.is_none());
        let s = start(&permanents, FOREST);
        assert!(playable_lands(&s, P0).cards[0].permissions.is_none());
    }
}

/// Rules 601.3 / 400.7d: "you may cast this card from your graveyard. If you
/// do, it enters with [a counter]": not when it was cast from there by
/// another permission, which its player may name.
#[test]
fn a_card_cast_from_the_graveyard_by_its_own_permission() {
    let revenant = CardDefinition::creature(
        OracleId::new("test-own-permission"),
        "Test Revenant",
        "{0}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![]))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: 1.into(),
        condition: Some(Condition::CastByItsPermission),
    }));
    let door = with_static(
        "Grave Door",
        StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_graveyard().you_own(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        },
    );
    let power = |s: &GameState, by: Option<ObjectId>| {
        let card = s.find_in_graveyard_named(P0, "Test Revenant").unwrap();
        let action = GameAction::cast(P0, card).permission(by).build();
        let s = resolve_top(&act(s, action));
        let id = s.find_on_battlefield_named(P0, "Test Revenant").unwrap();
        pt(&s, id).0
    };
    let alone = Scenario::new()
        .card_in_graveyard(P0, revenant.clone())
        .build();
    assert_eq!(power(&alone, None), 3);
    let s = Scenario::new()
        .card_in_graveyard(P0, revenant)
        .permanent(P0, door)
        .build();
    let card = s.find_in_graveyard_named(P0, "Test Revenant").unwrap();
    let door = s.find_on_battlefield_named(P0, "Grave Door").unwrap();
    assert_eq!(power(&s, Some(card)), 3);
    assert_eq!(power(&s, Some(door)), 2);
}

/// A sorcery that lets its controller cast one spell among the cards of
/// `zone`, for free, and exiles it instead of putting it into a graveyard.
fn offering_one_of(zone: ObjectFilter) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-offer"), "Test Offer", "{0}").spell(
        vec![],
        Effect::may_cast(Objects::Matching(zone), true).exiled_instead_of_graveyard(),
    )
}
fn offered(s: Scenario, zone: ObjectFilter) -> GameState {
    let s = s.card_in_hand(P0, offering_one_of(zone)).build();
    let offer = s.find_in_hand_named(P0, "Test Offer").unwrap();
    resolve_top(&cast_from(&s, P0, offer, vec![], Payment::default()).unwrap())
}

/// Rule 608.2g: "you may cast a spell from your graveyard" is one choice:
/// which one, or none. The player isn't asked which card first and whether
/// to cast it after.
#[test]
fn rule_608_2g_which_spell_to_cast_and_whether_is_one_choice() {
    let graveyard = || Scenario::new().graveyard(P0, &[BURST_LIGHTNING, LIGHTNING_BOLT, FOREST]);
    let s = offered(graveyard(), ObjectFilter::card_in_graveyard().you_own());
    let burst = s.find_in_graveyard(P0, &BURST_LIGHTNING).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let request = queries::request(&s).unwrap();
    let queries::Asked::Play {
        cards, may_decline, ..
    } = &request.asked
    else {
        panic!("{request:?}")
    };
    assert_eq!((cards.as_slice(), may_decline), (&[burst, bolt][..], &true));
    let words = request.words.unwrap();
    assert_eq!(
        words.text,
        "Cast a spell from your graveyard without paying its mana cost"
    );
    let offer = queries::pending_cast(&s).unwrap();
    assert_eq!(offer.castable, [burst, bolt]);
    assert!(!offer.required);

    for (card, other, damage) in [(burst, bolt, 2), (bolt, burst, 3)] {
        let s = cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap();
        assert!(s.pending.is_none(), "one spell and no more");
        assert!(s.play_permissions.is_empty(), "nor may the other be later");
        let s = resolve_top(&s);
        assert_eq!(s.player(P1).life, 20 - damage);
        assert!(
            s.object(other)
                .is_some_and(|o| o.zone == Zone::Graveyard(P0))
        );
        assert_eq!(s.exile.len(), 1, "the one cast is exiled");
    }
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none() && s.play_permissions.is_empty() && s.exile.is_empty());
}

/// Rule 601.3: declining to cast a card now leaves another effect's
/// permission to cast it alone.
#[test]
fn rule_601_3_declining_a_cast_leaves_another_permission() {
    for cards in [&[LIGHTNING_BOLT][..], &[LIGHTNING_BOLT, BURST_LIGHTNING]] {
        let s = Scenario::new()
            .graveyard(P0, cards)
            .card_in_hand(
                P0,
                offering_one_of(ObjectFilter::card_in_graveyard().you_own()),
            )
            .mana(P0, ManaType::Red, 1);
        let mut s = s.build();
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        permission(&mut s, bolt, |p| {
            p.until = PlayUntil::EndOfTurn;
            p.granted_by = Some(P0);
            p.cast_only = true;
        });
        let offer = s.find_in_hand_named(P0, "Test Offer").unwrap();
        let s = resolve_top(&cast_from(&s, P0, offer, vec![], Payment::default()).unwrap());
        let s = option(&s, P0, 0);
        assert_eq!(s.play_permissions.len(), 1);
        let bolted = vec![Target::Player(P1)];
        cast_from(&s, P0, bolt, bolted, Payment::from_pool()).expect("it may still be cast");
    }
}
