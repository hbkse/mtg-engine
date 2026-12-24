use crate::helpers::*;
use crate::ids::EATEN_ALIVE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eaten Alive: As an additional cost to cast this spell, sacrifice a creature or pay {3}{B}. Exile target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EATEN_ALIVE, "Eaten Alive", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: creatures_you_control(),
            mana: cost("{3}{B}"),
        }))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::exile(Objects::Target(0)),
        )
}
