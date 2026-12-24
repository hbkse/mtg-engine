use crate::helpers::*;
use crate::ids::BUBBLING_CAULDRON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Bubbling Cauldron: {1}, {T}, Sacrifice a creature: You gain 4 life.
// {1}, {T}, Sacrifice a creature named Festering Newt: Each opponent loses 4 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BUBBLING_CAULDRON, "Bubbling Cauldron", "{2}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![],
                Effect::gain_life(4),
            )
            .with_text("{1}, {T}, Sacrifice a creature: You gain 4 life."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::creature()
                            .you_control()
                            .named("Festering Newt"),
                    ),
                ],
                vec![],
                drain_that_much(4),
            )
            .with_text("{1}, {T}, Sacrifice a creature named Festering Newt: Each opponent loses 4 life. You gain life equal to the life lost this way."),
        )
}
