use crate::ids::CLONE;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Clone: You may have this creature enter as a copy of any creature on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLONE, "Clone", "{3}{U}", &["Shapeshifter"], 0, 0).with_ability(
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions::default(),
            then: None,
        }),
    )
}
