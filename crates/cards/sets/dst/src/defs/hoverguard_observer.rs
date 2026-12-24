use crate::ids::HOVERGUARD_OBSERVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hoverguard Observer: Flying
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOVERGUARD_OBSERVER,
        "Hoverguard Observer",
        "{2}{U}{U}",
        &["Drone"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
    }))
}
