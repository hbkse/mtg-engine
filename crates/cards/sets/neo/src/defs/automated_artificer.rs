use crate::helpers::*;
use crate::ids::AUTOMATED_ARTIFICER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Automated Artificer: {T}: Add {C}. Spend this mana only to activate an ability or cast an artifact spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUTOMATED_ARTIFICER,
        "Automated Artificer",
        "{2}",
        &["Artificer"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
