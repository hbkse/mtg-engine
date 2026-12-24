use crate::helpers::*;
use crate::ids::MIRRORMADE;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Mirrormade: You may have this enchantment enter as a copy of any artifact or enchantment on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIRRORMADE, "Mirrormade", "{1}{U}{U}").with_ability(
        Ability::Static(StaticAbility::EntersAsCopy {
            of: artifact_or_enchantment(),
            except: CopyExceptions::default(),
            then: None,
        }),
    )
}
