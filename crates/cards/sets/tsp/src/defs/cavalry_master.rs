use crate::helpers::*;
use crate::ids::CAVALRY_MASTER;
use mtg_engine_core::ability::{Ability, KeywordAbility, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Cavalry Master: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// Other creatures you control with flanking have flanking. (Each instance of flanking triggers separately.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVALRY_MASTER,
        "Cavalry Master",
        "{2}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(Ability::flanking())
    // Rule 702.25b: the granted instance triggers on its own.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control()
            .other()
            .with_keyword_ability(KeywordAbility::Flanking, true),
        ability: Box::new(Ability::flanking()),
    }))
}
