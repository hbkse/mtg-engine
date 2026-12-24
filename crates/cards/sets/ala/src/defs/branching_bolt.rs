use crate::ids::BRANCHING_BOLT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Branching Bolt: Choose one or both —
// • Branching Bolt deals 3 damage to target creature with flying.
// • Branching Bolt deals 3 damage to target creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRANCHING_BOLT, "Branching Bolt", "{1}{R}{G}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().with_keyword(Keyword::Flying),
                    )],
                    Effect::damage(3, 0),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().without_keyword(Keyword::Flying),
                    )],
                    Effect::damage(3, 0),
                ),
            ],
        )
        .choosing_at_least(1)
}
