use crate::ids::EMERGENCY_REGENERATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Emergency Regeneration: Artifacts you control gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: the artifacts it affects are fixed as it resolves.
    let yours = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )
    };
    CardDefinition::instant(EMERGENCY_REGENERATION, "Emergency Regeneration", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(yours(), Keyword::Hexproof),
            Effect::gain_keyword(yours(), Keyword::Indestructible),
        ]),
    )
}
