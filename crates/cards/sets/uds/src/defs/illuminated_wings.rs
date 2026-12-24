use crate::helpers::*;
use crate::ids::ILLUMINATED_WINGS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Illuminated Wings: Enchant creature
// Enchanted creature has flying.
// {2}, Sacrifice this Aura: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ILLUMINATED_WINGS,
        "Illuminated Wings",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this Aura: Draw a card."),
    )
}
