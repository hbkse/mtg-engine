use crate::helpers::*;
use crate::ids::WEIGH_DOWN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Weigh Down: As an additional cost to cast this spell, exile a creature card from your graveyard.
// Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WEIGH_DOWN, "Weigh Down", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
            creature_card_in_your_graveyard(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            mtg_engine_core::effect::Effect::pump(0, -3, -3),
        )
}
