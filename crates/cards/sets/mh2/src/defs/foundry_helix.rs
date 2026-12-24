use crate::ids::FOUNDRY_HELIX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Foundry Helix: As an additional cost to cast this spell, sacrifice a permanent.
// Foundry Helix deals 4 damage to any target. If the sacrificed permanent was an artifact, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOUNDRY_HELIX, "Foundry Helix", "{1}{R}{W}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().you_control(),
        )))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(4, 0),
                // Rule 608.2h: judged as the permanent last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::PermanentsPaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Artifact),
                    },
                    Effect::gain_life(4),
                ),
            ]),
        )
}
