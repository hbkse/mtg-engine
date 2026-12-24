use crate::helpers::*;
use crate::ids::POMPOUS_GADABOUT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Pompous Gadabout: During your turn, this creature has hexproof.
// This creature can't be blocked by creatures that don't have a name.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POMPOUS_GADABOUT,
        "Pompous Gadabout",
        "{2}{G}",
        &["Human", "Citizen"],
        4,
        2,
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    // Rules 509.1b, 201.2a: a face-down creature has no name (708.2a).
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().nameless(true)),
    }))
}
