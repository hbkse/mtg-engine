use crate::helpers::*;
use crate::ids::BOOM_BOX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boom Box: {6}, {T}, Sacrifice this artifact: Destroy up to one target artifact, up to one target creature, and up to one target land.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOOM_BOX, "Boom Box", "{2}").with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis],
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .optional(),
                TargetSpec::creature().optional().separate_word(),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .optional()
                    .separate_word(),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
        .with_text("{6}, {T}, Sacrifice this artifact: Destroy up to one target artifact, up to one target creature, and up to one target land."),
    )
}
