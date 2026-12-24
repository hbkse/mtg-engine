use crate::ids::LEAF_ARROW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Leaf Arrow: Leaf Arrow deals 3 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEAF_ARROW, "Leaf Arrow", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::damage(3, 0),
    )
}
