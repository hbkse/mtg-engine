use crate::ids::MIRROR_IMAGE;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mirror Image: You may have this creature enter as a copy of a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRROR_IMAGE,
        "Mirror Image",
        "{2}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    // Rule 707.2, 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature().you_control(),
        except: CopyExceptions::default(),
        then: None,
    }))
}
