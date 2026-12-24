use crate::ids::STOMPED_BY_THE_FOOT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stomped by the Foot: Kicker—Sacrifice an artifact or creature. (You may sacrifice an artifact or creature in addition to any other costs as you cast this spell.)
// Target creature gets -2/-2 until end of turn. If this spell was kicked, that creature gets -5/-5 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STOMPED_BY_THE_FOOT, "Stomped by the Foot", "{1}{B}")
        .with_ability(Ability::kicker_with(vec![Cost::SacrificeMatching(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
        )]))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Kicked,
                Effect::pump(0, -5, -5),
                Effect::pump(0, -2, -2),
            ),
        )
}
