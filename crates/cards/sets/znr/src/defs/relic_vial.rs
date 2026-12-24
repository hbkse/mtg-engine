use crate::helpers::*;
use crate::ids::RELIC_VIAL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Relic Vial: {2}, {T}, Sacrifice a creature: Draw a card.
// As long as you control a Cleric, this artifact has "Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RELIC_VIAL, "Relic Vial", "{3}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Sacrifice a creature: Draw a card."),
        )
        .with_ability(self_static(
            you_control_one(ObjectFilter::permanent().subtype("Cleric")),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::dies(creatures_you_control()),
                        vec![],
                        drain(1),
                    )
                    .with_text("Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life."),
                ),
            },
        ))
}
