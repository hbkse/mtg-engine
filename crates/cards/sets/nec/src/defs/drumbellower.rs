use crate::helpers::*;
use crate::ids::DRUMBELLOWER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Drumbellower: Flying
// Untap all creatures you control during each other player's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRUMBELLOWER, "Drumbellower", "{2}{W}", &["Spirit"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(
            StaticAbility::UntapDuringOtherPlayersUntapSteps {
                filter: creatures_you_control(),
            },
        ))
}
