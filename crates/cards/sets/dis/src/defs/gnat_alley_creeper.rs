use crate::ids::GNAT_ALLEY_CREEPER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gnat Alley Creeper: This creature can't be blocked by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNAT_ALLEY_CREEPER,
        "Gnat Alley Creeper",
        "{2}{R}",
        &["Human", "Rogue"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
}
