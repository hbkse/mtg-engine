use crate::helpers::*;
use crate::ids::CATAPULT_FODDER_CATAPULT_CAPTAIN;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Catapult Fodder: At the beginning of combat on your turn, if you control three or more creatures that each have toughness greater than their power, transform this creature.
// // Catapult Captain: {2}{B}, {T}, Sacrifice another creature: Target opponent loses life equal to the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATAPULT_FODDER_CATAPULT_CAPTAIN,
        "Catapult Fodder",
        "{2}{B}",
        &["Zombie"],
        1,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(ObjectFilter::creature().toughness_above_power(), 3),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of combat on your turn, if you control three or more creatures that each have toughness greater than their power, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            CATAPULT_FODDER_CATAPULT_CAPTAIN,
            "Catapult Captain",
            "",
            &["Zombie"],
            2,
            6,
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{B}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![TargetSpec::opponent()],
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Toughness,
                    },
                },
            )
            .with_text("{2}{B}, {T}, Sacrifice another creature: Target opponent loses life equal to the sacrificed creature's toughness."),
        ),
    )
}
