use crate::helpers::*;
use crate::ids::HONORABLE_SCOUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Honorable Scout: When this creature enters, you gain 2 life for each black and/or red creature target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HONORABLE_SCOUT, "Honorable Scout", "{W}", &["Human", "Soldier", "Scout"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(
                        Box::new(count(
                            ObjectFilter::creature()
                                .color(Color::Black)
                                .color(Color::Red)
                                .controlled_by_target(0),
                        )),
                        2,
                    ),
                },
            )
            .with_text("When this creature enters, you gain 2 life for each black and/or red creature target opponent controls."),
        )
}
