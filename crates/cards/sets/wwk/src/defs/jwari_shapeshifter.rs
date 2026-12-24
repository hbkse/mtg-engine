use crate::ids::JWARI_SHAPESHIFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Jwari Shapeshifter: You may have this creature enter as a copy of any Ally creature on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JWARI_SHAPESHIFTER,
        "Jwari Shapeshifter",
        "{1}{U}",
        &["Shapeshifter", "Ally"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature().subtype("Ally"),
        except: CopyExceptions::default(),
        then: None,
    }))
}
