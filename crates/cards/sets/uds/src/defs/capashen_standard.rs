use crate::helpers::*;
use crate::ids::CAPASHEN_STANDARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Capashen Standard: Enchant creature
// Enchanted creature gets +1/+1.
// {2}, Sacrifice this Aura: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAPASHEN_STANDARD,
        "Capashen Standard",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this Aura: Draw a card."),
    )
}
