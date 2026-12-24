use crate::helpers::*;
use crate::ids::PURPLE_DRAGON_PUNKS;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Purple Dragon Punks: {T}: Add {R}. Spend this mana only to cast an artifact spell or to activate an ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURPLE_DRAGON_PUNKS,
        "Purple Dragon Punks",
        "{1}{R}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Red]),
        // Rule 106.6: artifact spells and any activated ability.
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(Artifact)),
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            other_costs: false,
            equip_abilities: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
