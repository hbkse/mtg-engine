use crate::ids::SHREDDING_WINDS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shredding Winds: Shredding Winds deals 7 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHREDDING_WINDS, "Shredding Winds", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::damage(7, 0),
    )
}
