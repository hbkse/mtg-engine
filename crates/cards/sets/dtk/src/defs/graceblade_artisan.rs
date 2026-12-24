use crate::helpers::*;
use crate::ids::GRACEBLADE_ARTISAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Graceblade Artisan: This creature gets +2/+2 for each Aura attached to it.
pub fn card() -> CardDefinition {
    let per_aura = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Aura").attached_to_this(),
            )),
            2,
        )
    };
    CardDefinition::creature(
        GRACEBLADE_ARTISAN,
        "Graceblade Artisan",
        "{2}{W}",
        &["Human", "Monk"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: per_aura(),
        toughness: per_aura(),
    }))
}
