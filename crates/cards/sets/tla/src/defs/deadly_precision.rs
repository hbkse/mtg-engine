use crate::helpers::*;
use crate::ids::DEADLY_PRECISION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deadly Precision: As an additional cost to cast this spell, pay {4} or sacrifice an artifact or creature.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEADLY_PRECISION, "Deadly Precision", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: artifact_or_creature().you_control(),
            mana: cost("{4}"),
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
