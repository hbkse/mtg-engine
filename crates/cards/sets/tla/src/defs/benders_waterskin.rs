use crate::helpers::*;
use crate::ids::BENDERS_WATERSKIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bender's Waterskin: Untap this artifact during each other player's untap step.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BENDERS_WATERSKIN, "Bender's Waterskin", "{3}")
        .with_ability(Ability::Static(
            StaticAbility::UntapDuringOtherPlayersUntapSteps {
                filter: ObjectFilter::attached_self(),
            },
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
