use crate::helpers::*;
use crate::ids::FLASH_PHOTOGRAPHY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flash Photography: You may cast this spell as though it had flash if it targets a permanent you control.
// Create a token that's a copy of target permanent.
// Flashback {4}{U}{U}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLASH_PHOTOGRAPHY, "Flash Photography", "{2}{U}{U}")
        // Rule 601.3d: judged with the target proposed.
        .with_ability(Ability::FlashIf(Condition::Matches {
            what: Objects::Target(0),
            filter: ObjectFilter::permanent().you_control(),
        }))
        .spell(
            vec![TargetSpec::permanent()],
            token_copy(Objects::Target(0), Default::default()),
        )
        .with_ability(Ability::flashback("{4}{U}{U}"))
}
