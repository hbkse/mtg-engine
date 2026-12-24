use crate::helpers::*;
use crate::ids::GUIDELIGHT_OPTIMIZER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guidelight Optimizer: {T}: Add {U}. Spend this mana only to cast an artifact spell or activate an ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUIDELIGHT_OPTIMIZER,
        "Guidelight Optimizer",
        "{1}{U}",
        &["Robot"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Blue]),
        // Rule 106.6: an artifact spell, or any activated ability.
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
