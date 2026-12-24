use crate::helpers::*;
use crate::ids::HYDRAULIC_HELPER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};

// Hydraulic Helper: Defender
// {T}: Add {U}. This mana can't be spent to cast a nonartifact spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYDRAULIC_HELPER,
        "Hydraulic Helper",
        "{1}{U}",
        &["Robot"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Defender])
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Blue]),
        restriction: Some(ManaRestriction::cant_cast_nonartifact_spells()),
        rider: None,
        persistent: false,
    }))
}
