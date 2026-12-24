use crate::helpers::*;
use crate::ids::SILENCE_THE_ECHO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Silence the Echo: As an additional cost to cast this spell, sacrifice a creature or planeswalker or pay {3}. Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SILENCE_THE_ECHO, "Silence the Echo", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: creature_or_planeswalker().you_control(),
            mana: cost("{3}"),
        }))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        )
}
