use crate::helpers::*;
use crate::ids::TURBULENT_DREAMS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Turbulent Dreams: As an additional cost to cast this spell, discard X cards.
// Return X target nonland permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TURBULENT_DREAMS, "Turbulent Dreams", "{U}{U}")
        // Rules 107.3a / 601.2b: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![TargetSpec::object(nonland_permanent()).exactly(Amount::X)],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
