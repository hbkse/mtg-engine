use crate::helpers::*;
use crate::ids::STIR_UP_TROUBLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stir Up Trouble: As an additional cost to cast this spell, sacrifice an artifact or creature or pay {4}.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STIR_UP_TROUBLE, "Stir Up Trouble", "{B}")
        // Rule 118.8: an additional cost with a choice.
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: artifact_or_creature().you_control(),
            mana: cost("{4}"),
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
