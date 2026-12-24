use crate::ids::NULL_ROD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Null Rod: Activated abilities of artifacts can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NULL_ROD, "Null Rod", "{2}").with_ability(Ability::Static(
        StaticAbility::cant_be_activated(ObjectFilter::permanent().with_type(CardType::Artifact)),
    ))
}
