use crate::ids::UNWINDING_CLOCK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Unwinding Clock: Untap all artifacts you control during each other player's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UNWINDING_CLOCK, "Unwinding Clock", "{4}").with_ability(
        Ability::Static(StaticAbility::UntapDuringOtherPlayersUntapSteps {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        }),
    )
}
