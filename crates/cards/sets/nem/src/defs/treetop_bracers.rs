use crate::ids::TREETOP_BRACERS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Treetop Bracers: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Enchanted creature gets +1/+1 and can't be blocked except by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TREETOP_BRACERS,
        "Treetop Bracers",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        // Rule 509.1b: a restriction on which creatures may block it.
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().without_keyword(Flying)),
    }))
}
