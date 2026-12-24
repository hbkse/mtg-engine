use crate::helpers::*;
use crate::ids::SURGE_OF_ZEAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surge of Zeal: Radiance — Target creature and each other creature that shares a color with it gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGE_OF_ZEAL, "Surge of Zeal", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(
            Objects::Matching(radiance(ObjectFilter::creature())),
            Keyword::Haste,
        ),
    )
}
