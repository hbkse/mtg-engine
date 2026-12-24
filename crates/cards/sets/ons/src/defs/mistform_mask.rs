use crate::helpers::*;
use crate::ids::MISTFORM_MASK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mistform Mask: Enchant creature
// {1}: Enchanted creature becomes the creature type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MISTFORM_MASK,
        "Mistform Mask",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            become_type_of_choice(Objects::Attached),
        )
        .with_text(
            "{1}: Enchanted creature becomes the creature type of your choice until end of turn.",
        ),
    )
}
