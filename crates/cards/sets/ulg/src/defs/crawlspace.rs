use crate::ids::CRAWLSPACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Crawlspace: No more than two creatures can attack you each combat.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRAWLSPACE, "Crawlspace", "{3}").with_ability(Ability::Static(
        StaticAbility::MaxAttackersEachCombat {
            n: 2,
            defending: Some(Who::You),
        },
    ))
}
