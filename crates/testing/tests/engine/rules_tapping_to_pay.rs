//! Paying costs by tapping permanents: convoke (702.51, granted by a
//! static), improvise (702.126), waterbend (701.67) and teamwork
//! (702.194).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::effect::{PlayTerms, PlayUntil};
use mtg_engine::*;

fn trinket(n: usize) -> CardDefinition {
    CardDefinition::artifact(
        OracleId::new(format!("test-trinket-{n}")),
        &format!("Trinket {n}"),
        "{1}",
    )
}

/// An ad-hoc sorcery with `cost` and improvise: "Draw a card."
fn improvise_sorcery(cost: &str) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-improvise"), "Improvised Draw", cost)
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::improvise())
}

fn artifacts(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.has_type(CardType::Artifact))
        .map(|o| o.id)
        .collect()
}

fn with(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

/// Rule 702.126a: each artifact tapped for improvise pays for {1} of the
/// spell's total cost; the rest is paid with mana.
#[test]
fn improvise_taps_artifacts_for_generic_mana() {
    let s = Scenario::new()
        .permanent(P0, trinket(1))
        .permanent(P0, trinket(2))
        .card_in_hand(P0, improvise_sorcery("{3}{U}"))
        .mana(P0, ManaType::Blue, 2)
        .library(P0, &[FOREST])
        .build();
    let spell = s.player(P0).hand[0];
    let tapped = artifacts(&s, P0);
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![],
        with(vec![AdditionalCost::Improvise(tapped.clone())]),
    )
    .unwrap();
    assert!(tapped.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{1}}{{U}} paid with mana"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Rule 702.126a: improvise pays only generic mana ...
#[test]
fn improvise_cant_pay_colored_mana() {
    let s = Scenario::new()
        .permanent(P0, trinket(1))
        .permanent(P0, trinket(2))
        .card_in_hand(P0, improvise_sorcery("{1}{U}"))
        .build();
    let spell = s.player(P0).hand[0];
    let err = cast_from(
        &s,
        P0,
        spell,
        vec![],
        with(vec![AdditionalCost::Improvise(artifacts(&s, P0))]),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

/// ... with untapped artifacts its caster controls, and only for a spell
/// with improvise.
#[test]
fn improvise_needs_untapped_artifacts_and_the_keyword() {
    let s = Scenario::new()
        .permanent(P0, trinket(1))
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, improvise_sorcery("{2}"))
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let spell = s.find_in_hand_named(P0, "Improvised Draw").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let err = cast_from(
        &s,
        P0,
        spell,
        vec![],
        with(vec![AdditionalCost::Improvise(vec![bear])]),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
    let err = try_cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        with(vec![AdditionalCost::Improvise(artifacts(&s, P0))]),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

/// Rules 702.51a / 610.5: "creature spells you cast have convoke": the
/// spell has convoke as it's cast, so its creatures may pay.
#[test]
fn granted_convoke_lets_creatures_pay() {
    let granter = CardDefinition::enchantment(OracleId::new("test-convoker"), "Convoker", "{2}")
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            ability: Box::new(Ability::Keyword(Keyword::Convoke)),
        }));
    let s = Scenario::new()
        .permanent(P0, granter)
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[BEAR_CUB])
        .build();
    let tapped: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_creature())
        .map(|o| o.id)
        .collect();
    let s = cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        with(vec![AdditionalCost::Convoke(tapped.clone())]),
    );
    assert!(tapped.iter().all(|id| s.object(*id).unwrap().tapped));
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 2);
}

/// Rules 702.51a / 107.3 / 601.2f: convoke applies to the total cost, in
/// which {X} is already the chosen number: creatures tapped for convoke pay
/// for the X part too (Transcendent Message, {X}{U}{U}{U}{U}, X = 2: two
/// non-blue creatures pay {X}, the pool pays {U}{U}{U}{U}).
#[test]
fn convoke_pays_for_x() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGING_REDCAP, SAVANNAH_LIONS])
        .hand(P0, &[TRANSCENDENT_MESSAGE])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let tapped: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_creature())
        .map(|o| o.id)
        .collect();
    let s = cast_x(
        &s,
        P0,
        &TRANSCENDENT_MESSAGE,
        vec![],
        2,
        with(vec![AdditionalCost::Convoke(tapped.clone())]),
    );
    assert!(tapped.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// A 2/2 creature with convoke for "{3}": "When this creature enters, you
/// gain 1 life for each creature that convoked it, then put a +1/+1 counter
/// on each creature that convoked it."
fn convoke_counter() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-convoked"),
        "Convoked",
        "{3}",
        &["Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::CreaturesThatConvokedIt,
                },
            },
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature().convoked_source()),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]))
        .with_text("test"),
    )
}

/// Rule 702.51c: the creatures tapped for convoke "convoked" the spell, and
/// the permanent it becomes remembers them (400.7d): "the number of
/// creatures that convoked it" counts one that has left the battlefield
/// since; "each creature that convoked it" is those still there. A
/// creature that didn't convoke it isn't one.
#[test]
fn the_creatures_that_convoked_it() {
    let destroy = CardDefinition::instant(OracleId::new("test-destroy"), "Destroy", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, LLANOWAR_ELVES])
        .card_in_hand(P0, convoke_counter())
        .card_in_hand(P0, destroy)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let card = s.find_in_hand_named(P0, "Convoked").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(with(vec![AdditionalCost::Convoke(bears.clone())]))
            .build(),
    );
    // The creature enters; its trigger waits on the stack while one of the
    // creatures that convoked it is destroyed.
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    let destroy = s.find_in_hand_named(P0, "Destroy").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, destroy)
            .targets(vec![Target::Object(bears[1])])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.object(bears[1]).is_none_or(|o| !o.is_on_battlefield()));
    let life = s.player(P0).life;
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 2, "both convoked it");
    let counters = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(bears[0]), 1);
    assert_eq!(counters(elves), 0, "it didn't convoke it");
}

/// A permanent that draws a card whenever its controller waterbends (rule
/// 701.67c).
fn waterbend_watcher() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-water-watcher"), "Watcher", "{U}").with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::bent(Who::You, Bending::Water)),
            vec![],
            Effect::draw(1),
        ),
    )
}

/// An ad-hoc artifact with "Waterbend {2}{U}: Draw a card."
fn waterbend_engine() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-water-engine"), "Water Engine", "{1}")
        .with_ability(
            Ability::activated(vec![Cost::waterbend("{2}{U}")], vec![], Effect::draw(1))
                .with_text("Waterbend {2}{U}: Draw a card."),
        )
}

fn waterbend(ids: Vec<ObjectId>) -> Payment {
    with(vec![AdditionalCost::Waterbend(ids)])
}

fn waterbent(s: &GameState) -> bool {
    s.history.this_turn.iter().any(|e| {
        matches!(
            e,
            GameEvent::Bent {
                player: P0,
                bending: Bending::Water
            }
        )
    })
}

/// Rules 701.67 / 701.67a / 701.67c: an activated ability's waterbend cost: each
/// artifact or creature tapped pays for {1} of its generic mana (a
/// summoning-sick creature too: it isn't a {T} cost), the rest is paid
/// with mana; paying it is waterbending.
#[test]
fn waterbend_ability_cost_taps_artifacts_and_creatures() {
    let s = Scenario::new()
        .permanent(P0, waterbend_engine())
        .permanent(P0, waterbend_watcher())
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let engine = s.find_on_battlefield_named(P0, "Water Engine").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = activate(&s, P0, engine, 0, vec![], waterbend(vec![engine, bear])).unwrap();
    assert!(s.object(engine).unwrap().tapped && s.object(bear).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert!(waterbent(&s));
    // The ability, and the watcher's trigger above it.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Rule 701.67a: tapping pays only generic mana; a waterbend cost paid
/// entirely with mana is still waterbending (701.67c).
#[test]
fn waterbend_pays_only_generic_mana() {
    let s = Scenario::new()
        .permanent(P0, waterbend_engine())
        .permanent(P0, trinket(1))
        .permanent(P0, trinket(2))
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let engine = s.find_on_battlefield_named(P0, "Water Engine").unwrap();
    let mut three = artifacts(&s, P0);
    three.retain(|id| *id != engine);
    three.push(s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    let err = activate(&s, P0, engine, 0, vec![], waterbend(three)).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");

    let s = Scenario::new()
        .permanent(P0, waterbend_engine())
        .permanent(P0, waterbend_watcher())
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let engine = s.find_on_battlefield_named(P0, "Water Engine").unwrap();
    let s = activate(&s, P0, engine, 0, vec![], Payment::from_pool()).unwrap();
    assert!(waterbent(&s));
    assert_eq!(s.stack.len(), 2, "paid with mana, it's still waterbending");
}

/// Rule 701.67b: as part of a spell's total cost, tapping pays only the
/// waterbend cost's generic mana, not the spell's own.
#[test]
fn waterbend_in_a_total_cost_pays_only_its_own_generic_mana() {
    let spell = CardDefinition::sorcery(OracleId::new("test-water-spell"), "Tide", "{2}{U}")
        .with_ability(Ability::AdditionalCost(Cost::waterbend("{2}")))
        .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .permanent(P0, trinket(1))
        .permanent(P0, trinket(2))
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.player(P0).hand[0];
    let mut all = artifacts(&s, P0);
    all.push(s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    let err = cast_from(&s, P0, card, vec![], waterbend(all.clone())).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
    let s = cast_from(&s, P0, card, vec![], waterbend(all[..2].to_vec())).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{2}}{{U}} paid with mana"
    );
    assert!(waterbent(&s));
}

/// Rules 107.3 / 701.67a: "as an additional cost, waterbend {X}": X is
/// chosen as it's cast, and tapped permanents pay for it.
#[test]
fn waterbend_x_as_an_additional_cost() {
    let spell = CardDefinition::sorcery(OracleId::new("test-water-x"), "Tide X", "{U}")
        .with_ability(Ability::AdditionalCost(Cost::waterbend("{X}")))
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.player(P0).hand[0];
    let creatures: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .x(3)
            .payment(waterbend(creatures.clone()))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(creatures.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{U}} and {{1}} of X");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Rules 118.12 / 701.67a / 702.21a: "ward—waterbend {3}": the targeting
/// player may pay by tapping their artifacts and creatures as the ward
/// trigger resolves.
#[test]
fn ward_waterbend_is_paid_by_tapping() {
    let warded = CardDefinition::creature(
        OracleId::new("test-water-ward"),
        "Warded Serpent",
        "{3}",
        &["Serpent"],
        3,
        4,
    )
    .with_ability(Ability::ward_with(
        ResolutionCost::waterbend("{3}"),
        "Waterbend {3}",
    ));
    let s = Scenario::new()
        .permanent(P1, warded)
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let serpent = s.find_on_battlefield_named(P1, "Warded Serpent").unwrap();
    let creatures = s
        .find_all_on_battlefield(P0, &BEAR_CUB)
        .into_iter()
        .chain(s.find_all_on_battlefield(P0, &LLANOWAR_ELVES))
        .collect::<Vec<_>>();
    let red = s
        .player(P0)
        .mana_pool
        .units
        .iter()
        .position(|u| u.kind == ManaType::Red)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(serpent)],
        Payment::from_pool().with_pool(vec![red]),
    );
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::PayCost {
                waterbend: asks_waterbend,
                ..
            },
        ..
    }) = &s.pending
    else {
        panic!("expected the ward payment, got {:?}", s.pending);
    };
    assert!(*asks_waterbend);
    // The two creatures pay {2}, the colorless mana left pays {1}.
    let s = pay(&s, P0, Some(waterbend(creatures.clone())));
    assert!(creatures.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(s.stack.len(), 1, "the Bolt wasn't countered");
    let s = resolve_top(&s);
    assert_eq!(s.object(serpent).unwrap().damage, 3);
}

/// An ad-hoc teamwork 2 sorcery: "Exile target creature with mana value 3
/// or less. If this spell was cast using teamwork, instead exile target
/// creature and you gain 3 life."
fn teamwork_sorcery() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-teamwork"), "Team Exile", "{B}")
        .with_ability(Ability::teamwork(2))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::creature().max_mana_value(3)).unless_teamwork(),
                TargetSpec::creature().if_teamwork(),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::when(Condition::CastUsingTeamwork, Effect::gain_life(3)),
            ]),
        )
}

fn teamwork(ids: Vec<ObjectId>) -> Payment {
    with(vec![AdditionalCost::Teamwork(ids)])
}

fn teamwork_position() -> GameState {
    Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, teamwork_sorcery())
        .mana(P0, ManaType::Black, 1)
        .build()
}

/// Rules 702.194 / 702.194a-c: cast using teamwork (creatures with total power 2
/// tapped), the spell has only the teamwork version's target (601.2c) and
/// knows it was cast using teamwork.
#[test]
fn teamwork_targets_and_cast_using_teamwork() {
    let s = teamwork_position();
    let card = s.player(P0).hand[0];
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Without teamwork, the Angel (mana value 5) isn't a legal target.
    let err = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert!(err.is_err());
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(angel)],
        teamwork(vec![bear]),
    )
    .unwrap();
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::Tapped {
            paid_for: Some(TapCost::Teamwork),
            ..
        }
    )));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 702.194a: teamwork needs untapped creatures with total power N or
/// more, each tapped for this cost only.
#[test]
fn teamwork_needs_enough_power() {
    let s = teamwork_position();
    let card = s.player(P0).hand[0];
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let err = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(angel)],
        teamwork(vec![elves]),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
    let err = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(angel)],
        teamwork(vec![bear, bear]),
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
    // Without teamwork: a mana value 3 or less creature, no life.
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 601.2c / 702.194c: a spell whose only legal targets are those it has
/// when it's cast using teamwork can be cast so, and is offered so where
/// there's enough power to tap.
#[test]
fn a_spell_with_targets_only_with_teamwork_can_be_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, teamwork_sorcery())
        .mana(P0, ManaType::Black, 1);
    let s = s.build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let card = s.player(P0).hand[0];
    let offered = queries::playable_cards(&s, P0).cards;
    let offered = offered.iter().find(|c| c.object == card).expect("offered");
    let cast = apply(&s, offered.action.clone(), &ApplyFlags::NONE).unwrap();
    assert!(cast.object(angel).unwrap().tapped);
    assert_eq!(resolve_top(&cast).player(P0).life, 23);
    // Tapped already, it can't be tapped for it.
    let mut s = s;
    s.object_mut(angel).unwrap().tapped = true;
    assert!(!queries::can_cast(&s, card, false, None));
    // Of the creatures that make its mana, no more are tapped for teamwork
    // than it takes.
    let with_elves = |elves: usize| {
        let card = CardDefinition::sorcery(OracleId::new("test-team-pull"), "Team Pull", "{G}")
            .with_ability(Ability::teamwork(2))
            .spell(
                vec![
                    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                        .unless_teamwork(),
                    TargetSpec::creature().if_teamwork(),
                ],
                Effect::exile(Objects::Target(0)),
            );
        let s = Scenario::new()
            .battlefield(P0, &vec![LLANOWAR_ELVES; elves])
            .card_in_hand(P0, card)
            .build();
        queries::can_cast(&s, s.player(P0).hand[0], false, None)
    };
    assert!(with_elves(3));
    assert!(!with_elves(2));
}

/// A spell without teamwork can't be cast "using teamwork".
#[test]
fn teamwork_needs_the_keyword() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let err = try_cast(&s, P0, &LLANOWAR_ELVES, vec![], teamwork(vec![bear])).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

/// Rule 701.26a: with {T} in the same cost, the permanent is tapped for
/// that and can't also be tapped to pay the waterbend cost.
#[test]
fn waterbend_cant_tap_the_source_of_a_tap_ability() {
    let pump = CardDefinition::artifact(OracleId::new("test-water-pump"), "Water Pump", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::waterbend("{1}"), Cost::Tap],
                vec![],
                Effect::draw(1),
            )
            .with_text("Waterbend {1}, {T}: Draw a card."),
        );
    let s = Scenario::new()
        .permanent(P0, pump)
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let pump = s.find_on_battlefield_named(P0, "Water Pump").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let err = activate(&s, P0, pump, 0, vec![], waterbend(vec![pump])).unwrap_err();
    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
    let s = activate(&s, P0, pump, 0, vec![], waterbend(vec![bear])).unwrap();
    assert!(s.object(pump).unwrap().tapped && s.object(bear).unwrap().tapped);
}

/// An ad-hoc sorcery: "Exile target card from a graveyard. You may cast it
/// this turn by waterbending {X} rather than paying its mana cost, where X
/// is its mana value."
fn tidal_theft() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-tidal-theft"), "Tidal Theft", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    waterbend_for_mana_value: true,
                    ..Default::default()
                },
            },
        ]),
    )
}

/// Rules 118.9 / 118.9b / 701.67a: an effect lets a card be cast by
/// waterbending {X}, X its mana value, rather than paying its mana cost;
/// that's then the only way it's cast, and tapped permanents pay the
/// generic mana it is.
#[test]
fn waterbend_as_an_alternative_cost() {
    let s = Scenario::new()
        .card_in_hand(P0, tidal_theft())
        .graveyard(P1, &[BEAR_CUB])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let theft = s.player(P0).hand[0];
    let bear = s.player(P1).graveyard[0];
    let blue = s
        .player(P0)
        .mana_pool
        .units
        .iter()
        .position(|u| u.kind == ManaType::Blue)
        .unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            theft,
            vec![Target::Object(bear)],
            Payment::from_pool().with_pool(vec![blue]),
        )
        .unwrap(),
    );
    let bear = exiled(&s, &BEAR_CUB);
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    // Paying its mana cost isn't how it's cast this way.
    let err = cast_from(&s, P0, bear, vec![], Payment::from_pool()).unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
    // Waterbend {2}: the Elves pay {1}, the colorless mana {1}.
    let payment = Payment {
        alternative: Some(AlternativeCost::WaterbendManaValue),
        ..waterbend(vec![elves])
    };
    let s = cast_from(&s, P0, bear, vec![], payment).unwrap();
    assert!(s.object(elves).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::Bent {
            bending: Bending::Water,
            ..
        }
    )));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// The alternative cost is only for a card an effect lets be cast that way.
#[test]
fn waterbend_alternative_cost_needs_the_effect() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let err = try_cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WaterbendManaValue),
            ..Payment::from_pool()
        },
    )
    .unwrap_err();
    assert!(matches!(err, InvalidAction::InvalidChoice { .. }), "{err}");
}

/// Rules 702.51c / 608.2h: "creatures that share a creature type with a
/// creature that convoked this spell": one that has left the battlefield
/// since still convoked it, and is judged as it last existed.
#[test]
fn rule_702_51c_a_creature_that_convoked_and_left_still_convoked_it() {
    let judgment = CardDefinition::instant(OracleId::new("test-judgment"), "Judgment", "{1}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().shares(
                SharedQuality::CreatureType,
                ObjectFilter::creature().convoked_source(),
            ))),
        );
    let bounce = CardDefinition::instant(OracleId::new("test-bounce"), "Bounce", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    for leaves in [false, true] {
        let s = Scenario::new()
            .card_in_hand(P0, judgment.clone())
            .card_in_hand(P0, bounce.clone())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB, SIEGE_WURM])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let card = s.find_in_hand_named(P0, "Judgment").unwrap();
        let payment = Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears])],
            ..Payment::default()
        };
        let mut s = cast_from(&s, P0, card, vec![], payment).unwrap();
        if leaves {
            let card = s.find_in_hand_named(P0, "Bounce").unwrap();
            let target = vec![Target::Object(bears)];
            s = resolve_top(&cast_from(&s, P0, card, target, Payment::default()).unwrap());
        }
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
        assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_some());
    }
}

/// Rules 702.51c / 701.50b: "each creature that convoked this spell connives"
/// as the spell itself resolves, one that has left the battlefield too.
#[test]
fn a_resolving_spell_knows_the_creatures_that_convoked_it() {
    let scheme = CardDefinition::sorcery(OracleId::new("test-scheme"), "Scheme", "{2}")
        .with_keywords(&[Keyword::Convoke])
        .spell(vec![], Effect::connive_objects(Objects::ConvokedThis));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES, FOREST])
        .card_in_hand(P0, scheme)
        .library(P0, &[BEAR_CUB, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let card = s.find_in_hand_named(P0, "Scheme").unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![AdditionalCost::Convoke(vec![bear])],
                ..Payment::tap(&[forest])
            })
            .build(),
    );
    let s = resolve_top(&s);
    // The one card drawn is the one discarded.
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 1, "one creature convoked it");
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Rule 702.194b: "whenever you cast a spell using teamwork" sees only a
/// spell whose teamwork cost was paid.
#[test]
fn casting_a_spell_using_teamwork_triggers() {
    let assistant =
        CardDefinition::artifact(OracleId::new("test-assistant"), "Test Assistant", "{0}")
            .with_ability(Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::in_zone(FilterZone::Any).cast_using_teamwork(),
                ),
                vec![],
                Effect::gain_life(1),
            ));
    let s = Scenario::new()
        .permanent(P0, assistant)
        .add_to(&teamwork_position());
    let card = s.player(P0).hand[0];
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let alone = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(alone.stack.len(), 1, "cast without teamwork");
    let team = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(elves)],
        teamwork(vec![bear]),
    )
    .unwrap();
    assert_eq!(team.stack.len(), 2);
    assert_eq!(resolve_top(&team).player(P0).life, 21);
}

/// Rules 601.3c / 702.194b: "you may cast this spell as though it had flash
/// if you cast it using teamwork": judged with the payment as proposed.
#[test]
fn flash_if_cast_using_teamwork() {
    let sorcery = CardDefinition::sorcery(OracleId::new("test-quick"), "Test Quick", "{B}")
        .with_ability(Ability::teamwork(2))
        .with_ability(Ability::FlashIf(Condition::CastUsingTeamwork))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .card_in_hand(P0, sorcery)
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.player(P0).hand[0];
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    assert!(
        cast_from(&s, P0, card, vec![], teamwork(vec![elves])).is_err(),
        "not enough power: the cost isn't paid"
    );
    let s = resolve_top(&cast_from(&s, P0, card, vec![], teamwork(vec![bear])).unwrap());
    assert_eq!(s.player(P0).life, 21);
}
