use crate::helpers::*;
use crate::ids::FLAMEBRAIDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Flamebraider: {T}: Add two mana in any combination of colors. Spend this mana only to cast Elemental spells or activate abilities of Elemental sources.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEBRAIDER,
        "Flamebraider",
        "{1}{R}",
        &["Elemental", "Bard"],
        2,
        2,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::any_combination(Amount::Fixed(2)),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().subtype("Elemental")),
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Elemental")),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
