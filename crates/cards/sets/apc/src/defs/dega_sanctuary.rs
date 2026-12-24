use crate::helpers::*;
use crate::ids::DEGA_SANCTUARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dega Sanctuary: At the beginning of your upkeep, if you control a black or red permanent, you gain 2 life. If you control a black permanent and a red permanent, you gain 4 life instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEGA_SANCTUARY, "Dega Sanctuary", "{2}{W}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            // Rule 603.4: either colour of permanent.
            you_control_one(
                ObjectFilter::permanent()
                    .color(Color::Black)
                    .color(Color::Red),
            ),
            vec![],
            Effect::If {
                condition: Condition::All(vec![
                    you_control_one(ObjectFilter::permanent().color(Color::Black)),
                    you_control_one(ObjectFilter::permanent().color(Color::Red)),
                ]),
                then: Box::new(Effect::gain_life(4)),
                otherwise: Some(Box::new(Effect::gain_life(2))),
            },
        )
        .with_text("At the beginning of your upkeep, if you control a black or red permanent, you gain 2 life. If you control a black permanent and a red permanent, you gain 4 life instead."),
    )
}
