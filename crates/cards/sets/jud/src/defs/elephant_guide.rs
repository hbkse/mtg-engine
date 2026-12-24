use crate::helpers::*;
use crate::ids::ELEPHANT_GUIDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Elephant Guide: Enchant creature
// Enchanted creature gets +3/+3.
// When enchanted creature dies, create a 3/3 green Elephant creature token.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ELEPHANT_GUIDE,
        "Elephant Guide",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::create_tokens(token("tsb", token_ids::ELEPHANT_3_3_GREEN), 1),
        )
        .with_text("When enchanted creature dies, create a 3/3 green Elephant creature token."),
    )
}
