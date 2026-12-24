use crate::ids::NOBLE_STAND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Noble Stand: Whenever a creature you control blocks, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NOBLE_STAND, "Noble Stand", "{4}{W}").with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::creature().you_control(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever a creature you control blocks, you gain 2 life."),
    )
}
