use crate::helpers::*;
use crate::ids::PROCESSOR_ASSAULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Processor Assault: Devoid (This card has no color.)
// As an additional cost to cast this spell, put a card an opponent owns from exile into that player's graveyard.
// Processor Assault deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROCESSOR_ASSAULT, "Processor Assault", "{1}{R}")
        .devoid()
        // Rules 601.2b / 118.3.
        .with_ability(Ability::AdditionalCost(Cost::put_into_graveyard(
            opponent_card_in_exile(),
            1,
        )))
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
