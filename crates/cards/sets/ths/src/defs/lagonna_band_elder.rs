use crate::helpers::*;
use crate::ids::LAGONNA_BAND_ELDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lagonna-Band Elder: When this creature enters, if you control an enchantment, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAGONNA_BAND_ELDER,
        "Lagonna-Band Elder",
        "{2}{W}",
        &["Centaur", "Advisor"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
                1,
            ),
            vec![],
            Effect::gain_life(3),
        )
        .with_text("When this creature enters, if you control an enchantment, you gain 3 life."),
    )
}
