use crate::helpers::*;
use crate::ids::CLEVER_IMPERSONATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Clever Impersonator: You may have this creature enter as a copy of any nonland permanent on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEVER_IMPERSONATOR,
        "Clever Impersonator",
        "{2}{U}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: nonland_permanent(),
        except: CopyExceptions::default(),
        then: None,
    }))
}
