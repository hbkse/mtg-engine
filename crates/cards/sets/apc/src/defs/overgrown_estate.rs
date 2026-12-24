use crate::ids::OVERGROWN_ESTATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Overgrown Estate: Sacrifice a land: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OVERGROWN_ESTATE, "Overgrown Estate", "{W}{B}{G}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("Sacrifice a land: You gain 3 life."),
    )
}
