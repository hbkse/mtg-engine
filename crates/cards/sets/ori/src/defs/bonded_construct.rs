use crate::ids::BONDED_CONSTRUCT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Bonded Construct: This creature can't attack alone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONDED_CONSTRUCT,
        "Bonded Construct",
        "{1}",
        &["Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_alone(),
    }))
}
