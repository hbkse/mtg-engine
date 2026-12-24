use crate::helpers::*;
use crate::ids::LASH_OF_THE_BALROG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lash of the Balrog: As an additional cost to cast this spell, sacrifice a creature or pay {4}.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LASH_OF_THE_BALROG, "Lash of the Balrog", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: creatures_you_control(),
            mana: cost("{4}"),
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
