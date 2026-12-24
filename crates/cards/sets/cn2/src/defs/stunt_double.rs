use crate::ids::STUNT_DOUBLE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stunt Double: Flash
// You may have this creature enter as a copy of any creature on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STUNT_DOUBLE,
        "Stunt Double",
        "{3}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions::default(),
        then: None,
    }))
}
