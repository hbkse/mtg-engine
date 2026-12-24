use crate::helpers::*;
use crate::ids::ANNIHILATING_GLARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Annihilating Glare: As an additional cost to cast this spell, pay {4} or sacrifice an artifact or creature.
// Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANNIHILATING_GLARE, "Annihilating Glare", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: artifact_or_creature().you_control(),
            mana: cost("{4}"),
        }))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        )
}
