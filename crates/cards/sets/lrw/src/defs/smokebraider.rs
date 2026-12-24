use crate::helpers::*;
use crate::ids::SMOKEBRAIDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Smokebraider: {T}: Add two mana in any combination of colors. Spend this mana only to cast Elemental spells or activate abilities of Elementals.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOKEBRAIDER,
        "Smokebraider",
        "{1}{R}",
        &["Elemental", "Shaman"],
        1,
        1,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::AnyCombination {
            count: Amount::Fixed(2),
            options: all_colors(),
            colors_of: None,
        },
        // Rule 106.6: also pays the other costs of an Elemental spell.
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().subtype("Elemental")),
            abilities_of: Some(ObjectFilter::permanent().subtype("Elemental")),
            other_costs: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
