use crate::helpers::*;
use crate::ids::TENDRILS_OF_DESPAIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Tendrils of Despair: As an additional cost to cast this spell, sacrifice a creature.
// Target opponent discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TENDRILS_OF_DESPAIR, "Tendrils of Despair", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::opponent()],
            discard_for(2, PlayerRef::Target(0)),
        )
}
