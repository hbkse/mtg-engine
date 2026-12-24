use crate::helpers::*;
use crate::ids::CLERIC_CLASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::*;

// Cleric Class: (Gain the next level as a sorcery to add its ability.)
// If you would gain life, you gain that much life plus 1 instead.
// {3}{W}: Level 2
// Whenever you gain life, put a +1/+1 counter on target creature you control.
// {4}{W}: Level 3
// When this Class becomes level 3, return target creature card from your graveyard to the battlefield. You gain life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::class(CLERIC_CLASS, "Cleric Class", "{W}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Plus(Amount::Fixed(1)),
        }))
        .class_level(
            2,
            "{3}{W}",
            vec![
                Ability::triggered(
                    Trigger::gains_life(Who::You, false),
                    vec![TargetSpec::object(creatures_you_control())],
                    plus_one_counter_on(Objects::Target(0)),
                )
                .with_text("Whenever you gain life, put a +1/+1 counter on target creature you control."),
            ],
        )
        .class_level(
            3,
            "{4}{W}",
            vec![
                Ability::triggered(
                    Trigger::this_class_becomes_level(3),
                    vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    Effect::seq(vec![
                        Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Quantity {
                                of: Objects::named("entered"),
                                what: Quantity::Toughness,
                            },
                        },
                    ]),
                )
                .with_text("When this Class becomes level 3, return target creature card from your graveyard to the battlefield. You gain life equal to that creature's toughness."),
            ],
        )
}
