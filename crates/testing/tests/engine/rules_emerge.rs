//! Emerge (rule 702.119): an alternative cost that sacrifices a creature and
//! is reduced by its mana value.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

/// A 5/5 for {5}{U}{U} with "Emerge {4}{U}{U}" and "When you cast this
/// spell, you gain 2 life."
fn emerger() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-emerger"),
        "Test Emerger",
        "{5}{U}{U}",
        &["Eldrazi"],
        5,
        5,
    )
    .with_ability(Ability::emerge("{4}{U}{U}"))
    .with_ability(
        Ability::triggered(Trigger::you_cast_this_spell(), vec![], Effect::gain_life(2))
            .with_text("When you cast this spell, you gain 2 life."),
    )
}

/// A 1/1 with "When you sacrifice this creature while casting a spell with
/// emerge, draw a card."
fn emissary() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-emissary"),
        "Test Emissary",
        "{1}{G}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::sacrificed_to_emerge(), vec![], Effect::draw(1)).with_text(
            "When you sacrifice this creature while casting a spell with emerge, draw a card.",
        ),
    )
}

/// Paying the emerge cost, sacrificing `sacrificed` (if any).
fn emerging(sacrificed: Option<ObjectId>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Emerge),
        additional: sacrificed.into_iter().map(AdditionalCost::Emerge).collect(),
        ..Payment::from_pool()
    }
}

fn emerge_position(blue: u32) -> GameState {
    Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, emerger())
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, blue)
        .build()
}

/// Rules 702.119a / 702.119c / 601.2f / 601.2h: cast for its emerge cost,
/// the creature chosen is sacrificed as the cost is paid and the total cost
/// is reduced by generic mana equal to its mana value (Hill Giant, 4:
/// {4}{U}{U} costs {U}{U}); the spell's cast trigger still triggers.
#[test]
fn rule_702_119a_emerge_sacrifices_a_creature_and_reduces_by_its_mana_value() {
    let s = emerge_position(2);
    let card = s.find_in_hand_named(P0, "Test Emerger").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "{{U}}{{U}} doesn't pay its mana cost"
    );
    let cast = cast_from(&s, P0, card, vec![], emerging(Some(giant))).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{U}}{{U}} paid");
    assert!(cast.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(cast.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(cast.stack.len(), 2, "the spell and its cast trigger");
    let spell = spell_at(&cast, 0);
    assert_eq!(
        cast.object(spell).unwrap().alternative_cost_paid,
        Some(AlternativeCost::Emerge)
    );
    let life = cast.player(P0).life;
    let done = resolve_top(&resolve_top(&cast));
    assert_eq!(done.player(P0).life, life + 2);
    assert!(done.find_on_battlefield_named(P0, "Test Emerger").is_some());
}

/// Rules 702.119a / 118.7a: the reduction reduces only generic mana: a
/// creature of mana value 5 still leaves {U}{U} to pay.
#[test]
fn rule_702_119a_emerge_reduces_only_generic_mana() {
    let s = emerge_position(1);
    let card = s.find_in_hand_named(P0, "Test Emerger").unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], emerging(Some(angel))).is_err(),
        "{{U}} can't pay {{U}}{{U}}"
    );
    let s = emerge_position(2);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let card = s.find_in_hand_named(P0, "Test Emerger").unwrap();
    assert!(cast_from(&s, P0, card, vec![], emerging(Some(angel))).is_ok());
}

/// Rules 702.119a / 702.119c: the emerge cost sacrifices exactly one
/// creature its caster controls, and a creature is sacrificed for emerge
/// only when the emerge cost is paid.
#[test]
fn rule_702_119c_emerge_sacrifices_one_creature_you_control() {
    let s = emerge_position(7);
    let card = s.find_in_hand_named(P0, "Test Emerger").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, card, vec![], emerging(None)).is_err());
    assert!(cast_from(&s, P0, card, vec![], emerging(Some(bears))).is_err());
    let mut both = emerging(Some(giant));
    both.additional.push(AdditionalCost::Emerge(angel));
    assert!(cast_from(&s, P0, card, vec![], both).is_err());
    let not_emerging = Payment {
        additional: vec![AdditionalCost::Emerge(giant)],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, card, vec![], not_emerging).is_err());
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}

/// Rules 702.119c / 603.2 / 603.10a: "when you sacrifice this creature
/// while casting a spell with emerge" triggers for the emerge sacrifice
/// (put on the stack above the spell, 601.2i), not for another sacrifice.
#[test]
fn rule_702_119c_a_sacrifice_for_emerge_triggers_while_casting_with_emerge() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .permanent(P0, emissary())
        .card_in_hand(P0, emerger())
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let card = s.find_in_hand_named(P0, "Test Emerger").unwrap();
    let emissary_id = s.find_on_battlefield_named(P0, "Test Emissary").unwrap();
    let cast = cast_from(&s, P0, card, vec![], emerging(Some(emissary_id))).unwrap();
    assert_eq!(
        cast.stack.len(),
        3,
        "the spell, its cast trigger, the emissary's trigger"
    );
    let hand = cast.player(P0).hand.len();
    let mut after = cast.clone();
    while after.stack.len() > 1 {
        after = resolve_top(&after);
    }
    assert_eq!(after.player(P0).hand.len(), hand + 1, "drew a card");

    // Sacrificed for a plain additional cost: no trigger.
    let altar = CardDefinition::sorcery(OracleId::new("test-altar"), "Test Altar", "{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, emissary())
        .card_in_hand(P0, altar)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Altar").unwrap();
    let emissary_id = s.find_on_battlefield_named(P0, "Test Emissary").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(emissary_id)],
        ..Payment::from_pool()
    };
    let cast = cast_from(&s, P0, card, vec![], payment).unwrap();
    assert!(cast.find_in_graveyard_named(P0, "Test Emissary").is_some());
    assert_eq!(cast.stack.len(), 1, "no trigger");
}

/// Rule 702.119a: `cast_info` offers emerge with its sacrifice, and the
/// card can be cast with only the reduced cost available.
#[test]
fn rule_702_119a_emerge_is_offered_with_its_sacrifice() {
    let s = emerge_position(2);
    let card = s.find_in_hand_named(P0, "Test Emerger").unwrap();
    assert!(queries::can_cast(&s, card, false, None));
    let info = queries::cast_info(&s, card, false).unwrap();
    let emerge = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Emerge)
        .unwrap_or_else(|| panic!("emerge offered: {:?}", info.keyword_costs));
    assert_eq!(emerge.costs.len(), 1);
    assert_eq!(emerge.costs[0].count, 1);
    assert!(!emerge.costs[0].optional);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(emerge.costs[0].candidates.contains(&giant));
    let opponents = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!emerge.costs[0].candidates.contains(&opponents));
}

/// "Each Eldrazi spell you cast has emerge. The emerge cost is equal to its
/// mana cost."
fn emerge_granter() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-emerge-granter"),
        "Test Granter",
        "{1}",
        &["Squid"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().subtype("Eldrazi"),
        ability: Box::new(Ability::emerge_its_mana_cost()),
    }))
}

/// Rules 702.119a / 118.9a / 610.5: an emerge a spell is given, its cost the
/// spell's own mana cost: {5}{U}{U} less Hill Giant's 4 is {1}{U}{U}. A
/// spell with an emerge of its own may be cast for either.
#[test]
fn rule_702_119a_a_granted_emerge_costs_the_spells_own_mana_cost() {
    let plain = CardDefinition::creature(
        OracleId::new("test-plain-eldrazi"),
        "Plain Eldrazi",
        "{5}{U}{U}",
        &["Eldrazi"],
        5,
        5,
    );
    let position = |blue| {
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .permanent(P0, emerge_granter())
            .card_in_hand(P0, plain.clone())
            .card_in_hand(P0, emerger())
            .mana(P0, ManaType::Blue, blue)
            .build()
    };
    let s = position(3);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let card = s.find_in_hand_named(P0, "Plain Eldrazi").unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    let emerge = info
        .keyword_costs
        .iter()
        .find(|k| k.alternative == AlternativeCost::Emerge)
        .unwrap();
    assert_eq!(emerge.cost, "{5}{U}{U}");
    assert!(queries::can_cast(&s, card, false, None));
    let cast = cast_from(&s, P0, card, vec![], emerging(Some(giant))).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{1}}{{U}}{{U}} paid");
    assert!(cast_from(&position(2), P0, card, vec![], emerging(Some(giant))).is_err());

    // Its own emerge {4}{U}{U}, or the one it's given.
    let own = s.find_in_hand_named(P0, "Test Emerger").unwrap();
    let nth = |i| Payment {
        alternative_instance: Some(i),
        ..emerging(Some(giant))
    };
    let left = |i| {
        let cast = cast_from(&s, P0, own, vec![], nth(i)).unwrap();
        cast.player(P0).mana_pool.total()
    };
    assert_eq!((left(0), left(1)), (1, 0));
}

/// Rules 702.119a / 118.9a / 610.5 / 601.2b: "each creature spell you cast
/// has emerge. The emerge cost is equal to its mana cost": a spell with its
/// own emerge too is cast for whichever its caster announces, and the
/// permanent giving it emerge can be the creature sacrificed for it.
#[test]
fn rule_118_9a_a_granted_emerge_equal_to_the_mana_cost() {
    let nullkite = CardDefinition::creature(
        OracleId::new("test-nullkite"),
        "Test Nullkite",
        "{9}",
        &["Eldrazi"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        ability: Box::new(Ability::emerge_its_mana_cost()),
    }));
    let s = Scenario::new()
        .permanent(P0, nullkite)
        .battlefield(P0, &[HILL_GIANT])
        .card_in_hand(P0, emerger())
        .hand(P0, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let kite = s.find_on_battlefield_named(P0, "Test Nullkite").unwrap();
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let mine = s.find_in_hand_named(P0, "Test Emerger").unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let with = |instance: Option<usize>, sacrificed: ObjectId| Payment {
        alternative_instance: instance,
        ..emerging(Some(sacrificed))
    };
    let left = |s: &GameState| s.player(P0).mana_pool.total();

    // Serra Angel, {3}{W}{W}, less the Giant's 4: {W}{W}.
    let cast = cast_from(&s, P0, angel, vec![], with(None, giant)).unwrap();
    assert_eq!(left(&cast), 3);
    // The Nullkite itself pays for the emerge it gives.
    let cast = cast_from(&s, P0, angel, vec![], with(None, kite)).unwrap();
    assert_eq!(left(&cast), 3);
    assert!(
        cast.find_on_battlefield_named(P0, "Test Nullkite")
            .is_none()
    );
    assert!(cast_from(&s, P0, angel, vec![], with(Some(1), giant)).is_err());

    // Its own {4}{U}{U}, or the {5}{U}{U} of its mana cost, less 4.
    let own = cast_from(&s, P0, mine, vec![], with(Some(0), giant)).unwrap();
    assert_eq!(left(&own), 3);
    let granted = cast_from(&s, P0, mine, vec![], with(Some(1), giant)).unwrap();
    assert_eq!(left(&granted), 2);
    assert!(cast_from(&s, P0, mine, vec![], with(Some(2), giant)).is_err());
    let target = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, bolt, target, with(None, giant)).is_err(),
        "creature spells"
    );

    // A client is offered each.
    let options = |card| queries::cast_info(&s, card, false).unwrap().keyword_costs;
    let costs: Vec<(String, Option<usize>)> = options(mine)
        .into_iter()
        .map(|k| (k.cost, k.instance))
        .collect();
    assert_eq!(
        costs,
        vec![
            ("{4}{U}{U}".to_string(), Some(0)),
            ("{5}{U}{U}".to_string(), Some(1))
        ]
    );
    assert_eq!(options(angel)[0].costs[0].candidates.len(), 2);
    assert!(queries::can_cast(&s, angel, false, None));
    assert!(options(bolt).is_empty());
}

/// Rules 400.7d / 608.2h: a permanent's own enters trigger looks at the
/// creature sacrificed for its emerge cost as it last existed on the
/// battlefield, counters included; cast without it, there's none. A copy of
/// the spell sees the same creature (707.10).
#[test]
fn rule_400_7d_an_enters_trigger_sees_what_was_sacrificed_for_emerge() {
    let offspring = CardDefinition::creature(
        OracleId::new("test-offspring"),
        "Test Offspring",
        "{3}{W}",
        &["Alien"],
        2,
        2,
    )
    .with_ability(Ability::emerge("{5}{W}"))
    .with_ability(Ability::when_enters(Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Quantity {
            of: Objects::SacrificedForCost,
            what: Quantity::Toughness,
        },
    }));
    let twin = CardDefinition::instant(OracleId::new("test-twin"), "Test Twin", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::copy_spell(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(P0, offspring)
        .card_in_hand(P0, twin)
        .mana(P0, ManaType::White, 6)
        .build();
    let card = s.find_in_hand_named(P0, "Test Offspring").unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let plain = resolve_stack(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plain.player(P0).life, 20);
    let emerged = cast_from(&s, P0, card, vec![], emerging(Some(giant))).unwrap();
    assert_eq!(resolve_stack(&emerged).player(P0).life, 24, "a 4/4");
    let spell = spell_at(&emerged, 0);
    let twin = emerged.find_in_hand_named(P0, "Test Twin").unwrap();
    let copied = cast_from(
        &emerged,
        P0,
        twin,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(resolve_stack(&copied).player(P0).life, 28, "both");
}
