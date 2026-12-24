use crate::ids::PIERCE_THE_SKY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pierce the Sky: Pierce the Sky deals 7 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PIERCE_THE_SKY, "Pierce the Sky", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::damage(7, 0),
    )
}
