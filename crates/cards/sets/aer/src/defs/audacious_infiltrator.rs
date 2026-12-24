use crate::ids::AUDACIOUS_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Audacious Infiltrator: This creature can't be blocked by artifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUDACIOUS_INFILTRATOR,
        "Audacious Infiltrator",
        "{1}{W}",
        &["Dwarf", "Rogue"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
        ),
    }))
}
