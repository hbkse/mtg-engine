use crate::helpers::*;
use crate::ids::OAKEN_SIREN;
use mtg_engine_core::ability::Keyword::{Flying, Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Oaken Siren: Flying, vigilance
// {T}: Add {U}. Spend this mana only to cast an artifact spell or activate an ability of an artifact source.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OAKEN_SIREN,
        "Oaken Siren",
        "{1}{U}",
        &["Siren", "Pirate"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying, Vigilance])
    // Rule 106.6.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Blue]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
            abilities_of: Some(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
            ),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
