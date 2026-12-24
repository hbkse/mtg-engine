use crate::helpers::*;
use crate::ids::MASTERWORK_OF_INGENUITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Masterwork of Ingenuity: You may have this Equipment enter as a copy of any Equipment on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MASTERWORK_OF_INGENUITY, "Masterwork of Ingenuity", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().subtype("Equipment"),
            except: CopyExceptions::default(),
            then: None,
        }))
}
