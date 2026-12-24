//! Plot (rule 702.170): the special action from hand, cards an effect
//! makes plotted (702.170c), "when this card becomes plotted" (113.6k),
//! plot costs reduced (118.7a), and plotting from the top of the library
//! (702.170f).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn free() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    }
}

/// "Exile target spell. It becomes plotted."
fn plot_target_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-plot-spell"), "Plot Spell", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::BecomePlotted(Objects::named("exiled")),
        ]),
    )
}

/// Rules 702.170 / 702.170c / 702.170d: a spell exiled by an effect that makes it
/// plotted isn't countered or resolved: it's a plotted card, castable
/// without paying its mana cost at sorcery timing on a later turn.
#[test]
fn an_effect_makes_an_exiled_spell_plotted() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, plot_target_spell())
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    let plot = s.player(P0).hand[0];
    let s = act(
        &s,
        GameAction::cast(P0, plot)
            .targets(vec![Target::Object(s.stack[0].source_object())])
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "the bolt left the stack: {:?}", s.log);
    assert_eq!(s.player(P1).life, 20);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().card.name, "Lightning Bolt");
    assert_eq!(s.object(exiled).unwrap().plotted_turn, Some(1));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("becomes plotted"))
    );
    // Rule 702.170d: not this turn; on a later turn, free, as a sorcery.
    assert!(cast_from(&s, P0, exiled, vec![Target::Player(P1)], free()).is_err());
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    g.act(
        GameAction::cast(P0, exiled)
            .targets(vec![Target::Player(P1)])
            .payment(free())
            .build(),
    );
    g.resolve_top();
    assert_eq!(g.life(P1), 17);
}

/// A creature card with "When this card becomes plotted, it deals 2
/// damage to any target" and plot {1}.
fn plotted_shooter() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-plotted-shooter"),
        "Plotted Shooter",
        "{3}",
        &["Rogue"],
        3,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::BecomesPlotted,
        vec![TargetSpec::any_target()],
        Effect::damage(2, 0),
    ))
    .with_ability(Ability::plot("{1}"))
}

/// Rules 113.6k / 702.170a-b: "when this card becomes plotted" triggers in
/// exile as the special action (which doesn't use the stack) plots it,
/// controlled by its owner.
#[test]
fn becoming_plotted_by_the_special_action_triggers_in_exile() {
    let s = Scenario::new()
        .card_in_hand(P0, plotted_shooter())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.player(P0).hand[0];
    let s = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().plotted_turn, Some(1));
}

/// Rules 113.6k / 702.170c: it triggers when an effect makes the card
/// plotted, too, and not when it's merely exiled.
#[test]
fn becoming_plotted_by_an_effect_triggers_but_being_exiled_doesnt() {
    let exile_it = |plotted: bool| {
        let mut effects = vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand().you_own(),
                1,
            )
            .named("chosen"),
            Effect::exile(Objects::named("chosen")).named("exiled"),
        ];
        if plotted {
            effects.push(Effect::BecomePlotted(Objects::named("exiled")));
        }
        CardDefinition::sorcery(OracleId::new("test-exile-hand"), "Exile Hand", "{0}")
            .spell(vec![], Effect::seq(effects))
    };
    for plotted in [false, true] {
        let s = Scenario::new()
            .card_in_hand(P0, plotted_shooter())
            .card_in_hand(P0, exile_it(plotted))
            .build();
        let (shooter, sorcery) = (s.player(P0).hand[0], s.player(P0).hand[1]);
        let s = resolve_top(&act(&s, GameAction::cast(P0, sorcery).build()));
        let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose(&s, P0, vec![shooter])
        } else {
            s
        };
        assert_eq!(
            matches!(s.pending, Some(Decision::TriggerTargets { .. })),
            plotted,
            "plotted: {plotted}"
        );
    }
}

/// Rules 608.2n / 702.170c: "exile that spell instead of putting it into
/// your graveyard as it resolves. If you do, it becomes plotted."
#[test]
fn a_spell_exiled_as_it_resolves_becomes_plotted() {
    let lilah_like =
        CardDefinition::enchantment(OracleId::new("test-plot-resolved"), "Plot Resolved", "{0}")
            .with_ability(Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Instant)),
                vec![],
                Effect::ExileAsItResolves {
                    spells: Objects::Triggering,
                    counters: vec![],
                    optional: false,
                    plotted: true,
                    if_you_do: None,
                },
            ));
    let s = Scenario::new()
        .permanent(P0, lilah_like)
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
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17);
    let bolt = *s.exile.last().unwrap();
    assert_eq!(s.object(bolt).unwrap().card.name, "Lightning Bolt");
    assert_eq!(s.object(bolt).unwrap().plotted_turn, Some(1));
    assert!(s.player(P0).graveyard.is_empty());
}

/// Rules 702.170e / 118.7a: "plotting cards from your hand costs {2}
/// less" takes generic mana off the plot cost.
#[test]
fn plotting_from_hand_can_cost_less() {
    let cheaper =
        CardDefinition::enchantment(OracleId::new("test-cheap-plots"), "Cheap Plots", "{0}")
            .with_ability(Ability::Static(
                StaticAbility::plotting_from_hand_costs_less(2),
            ));
    let s = Scenario::new()
        .permanent(P0, cheaper)
        .hand(P0, &[SLICKSHOT_SHOW_OFF])
        .mana(P0, ManaType::Red, 1)
        .build();
    // Plot {1}{R} costs {R}.
    let card = s.find_in_hand(P0, &SLICKSHOT_SHOW_OFF).unwrap();
    let s = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().plotted_turn, Some(1));
}

/// "The top card of your library has plot. The plot cost is equal to its
/// mana cost. You may plot nonland cards from the top of your library."
fn library_plotter() -> CardDefinition {
    let top = || ObjectFilter::card_in_library().you_own().top_of_library();
    CardDefinition::enchantment(OracleId::new("test-library-plot"), "Library Plot", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: top(),
            ability: Box::new(Ability::plot_for_mana_cost()),
        }))
        .with_ability(Ability::Static(StaticAbility::MayPlot {
            cards: top().not_type(CardType::Land),
        }))
}

/// Rules 702.170f / 613.1f: the top card of the library has a granted plot
/// ability costing its mana cost, and is exiled from the library as it's
/// plotted; a cost reduction "from your hand" doesn't apply to it.
#[test]
fn a_card_is_plotted_from_the_top_of_the_library() {
    let cheaper =
        CardDefinition::enchantment(OracleId::new("test-cheap-plots"), "Cheap Plots", "{0}")
            .with_ability(Ability::Static(
                StaticAbility::plotting_from_hand_costs_less(2),
            ));
    let s = Scenario::new()
        .permanent(P0, library_plotter())
        .permanent(P0, cheaper)
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let top = s.player(P0).library[0];
    let second = s.player(P0).library[1];
    let plot = |s: &GameState, card| {
        apply(
            s,
            GameAction::plot(P0, card)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(plot(&s, second).is_err(), "only the top card");
    assert!(plot(&s, top).is_err(), "{{1}}{{G}} isn't reduced");
    let s = Scenario::new()
        .permanent(P0, library_plotter())
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let top = s.player(P0).library[0];
    let s = plot(&s, top).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.player(P0).library.len(), 1);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().card.name, "Grizzly Bears");
    assert_eq!(s.object(exiled).unwrap().plotted_turn, Some(1));
}

/// Rule 702.170f: a land on top can't be plotted ("nonland cards"), and a
/// card that isn't in hand can't be plotted without such an ability.
#[test]
fn plotting_from_the_library_needs_the_ability_and_a_nonland_card() {
    let s = Scenario::new()
        .permanent(P0, library_plotter())
        .library(P0, &[FOREST])
        .build();
    let top = s.player(P0).library[0];
    assert!(
        apply(&s, GameAction::plot(P0, top).build(), &ApplyFlags::NONE).is_err(),
        "a land"
    );
    let s = Scenario::new()
        .library(P0, &[SLICKSHOT_SHOW_OFF])
        .mana(P0, ManaType::Red, 2)
        .build();
    let top = s.player(P0).library[0];
    assert!(
        apply(
            &s,
            GameAction::plot(P0, top)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "plot works only from hand"
    );
}

/// Rule 702.170f: a top card with its own plot and the granted one is
/// plotted with either; `ability` picks which (its own first).
#[test]
fn a_card_with_two_plot_abilities_uses_the_chosen_one() {
    // Longhorn Sharpshooter: {2}{R}, plot {3}{R}.
    let board = || {
        Scenario::new()
            .permanent(P0, library_plotter())
            .library(P0, &[LONGHORN_SHARPSHOOTER])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = board();
    let top = s.player(P0).library[0];
    let with = |ability| {
        apply(
            &s,
            GameAction::plot(P0, top)
                .payment(Payment::from_pool())
                .ability(ability)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with(0).is_err(), "its own plot {{3}}{{R}}");
    let s = with(1).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "its mana cost {{2}}{{R}}"
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
}

/// Rule 107.3d: an X in a plot cost (Blaze, {X}{R}, plotted for its mana
/// cost) is chosen as the special action is taken; X for a cost without
/// one is refused.
#[test]
fn the_x_of_a_plot_cost_is_chosen_as_the_card_is_plotted() {
    let board = || {
        Scenario::new()
            .permanent(P0, library_plotter())
            .library(P0, &[BLAZE, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = board();
    let blaze = s.player(P0).library[0];
    let plot_x = |s: &GameState, card, x| {
        apply(
            s,
            GameAction::plot(P0, card)
                .payment(Payment::from_pool())
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(plot_x(&s, blaze, 3).is_err(), "{{3}}{{R}} with three mana");
    let plotted = plot_x(&s, blaze, 2).unwrap();
    assert_eq!(plotted.player(P0).mana_pool.total(), 0);
    let bolt = plotted.player(P0).library[0];
    assert_eq!(
        plot_x(&plotted, bolt, 1).unwrap_err(),
        InvalidAction::UnexpectedX { x: 1 }
    );
}
