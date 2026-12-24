use crate::ids::IRON_GIANT;
use mtg_engine_core::ability::Keyword::{Reach, Trample, Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};

// Iron Giant: Reach, vigilance, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_GIANT, "Iron Giant", "{7}", &["Demon"], 6, 6)
        .also_type(CardType::Artifact)
        .with_keywords(&[Reach, Vigilance, Trample])
}
