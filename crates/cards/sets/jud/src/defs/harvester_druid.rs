use crate::helpers::*;
use crate::ids::HARVESTER_DRUID;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Harvester Druid: {T}: Add one mana of any color that a land you control could produce.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARVESTER_DRUID,
        "Harvester Druid",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    // Rule 106.7: the colors those lands could produce now.
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::could_produce(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            true,
        )),
    ))
}
