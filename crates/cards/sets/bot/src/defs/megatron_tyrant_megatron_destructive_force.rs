use crate::helpers::*;
use crate::ids::MEGATRON_TYRANT_MEGATRON_DESTRUCTIVE_FORCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ManaProduce, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Megatron, Tyrant: More Than Meets the Eye {1}{R}{W}{B} (You may cast this card converted for {1}{R}{W}{B}.)
// Your opponents can't cast spells during combat.
// At the beginning of each of your postcombat main phases, you may convert Megatron. If you do, add {C} for each 1 life your opponents have lost this turn.
// Megatron, Destructive Force: Living metal (During your turn, this Vehicle is also a creature.)
// Whenever Megatron attacks, you may sacrifice another artifact. When you do, Megatron deals damage equal to the sacrificed artifact's mana value to target creature. If excess damage would be dealt to that creature this way, instead that damage is dealt to that creature's controller and you convert Megatron.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEGATRON_TYRANT_MEGATRON_DESTRUCTIVE_FORCE,
        "Megatron, Tyrant",
        "{3}{R}{W}{B}",
        &["Robot"],
        7,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{1}{R}{W}{B}"))
    .with_ability(self_static(
        Condition::DuringCombat {
            before_blockers: false,
        },
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PostcombatMain, Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Convert(Objects::This).named("converted"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("converted"),
                            filter: ObjectFilter::in_zone(FilterZone::Any),
                        },
                        Effect::produce(ManaProduce::ChoiceCounted {
                            options: vec![ManaType::Colorless],
                            count: Amount::SumEvents {
                                event: EventFilter::life_lost(Who::Opponent),
                                window: Window::ThisTurn,
                            },
                        }),
                    ),
                ])),
            },
        )
        .with_text("At the beginning of each of your postcombat main phases, you may convert Megatron. If you do, add {C} for each 1 life your opponents have lost this turn."),
    )
    .with_back_face(
        CardDefinition::artifact(
            MEGATRON_TYRANT_MEGATRON_DESTRUCTIVE_FORCE,
            "Megatron, Destructive Force",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 5)
        .with_color_indicator(&[Color::Red, Color::White, Color::Black])
        .with_ability(Ability::living_metal())
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .other(),
                    },
                    // Rule 603.12: the reflexive ability targets.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature()],
                        effect: Box::new(Effect::seq(vec![
                            Effect::DealDamageWithExcessTo {
                                from: Objects::This,
                                to: Objects::Target(0),
                                amount: Amount::Quantity {
                                    of: Objects::named("paid"),
                                    what: Quantity::ManaValue,
                                },
                                excess_to: PlayerRef::ControllerOfTarget(0),
                            }
                            .named("damage"),
                            Effect::when(
                                Condition::AmountAtLeast {
                                    amount: Amount::excess_named("damage"),
                                    n: 1,
                                },
                                Effect::Convert(Objects::This),
                            ),
                        ])),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever Megatron attacks, you may sacrifice another artifact. When you do, Megatron deals damage equal to the sacrificed artifact's mana value to target creature. If excess damage would be dealt to that creature this way, instead that damage is dealt to that creature's controller and you convert Megatron."),
        ),
    )
}
