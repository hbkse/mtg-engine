use crate::ids::PET_SEHLAT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pet Sehlat: This creature can't attack alone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PET_SEHLAT, "Pet Sehlat", "{2}{W}", &["Bear"], 4, 3).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_alone(),
        }),
    )
}
