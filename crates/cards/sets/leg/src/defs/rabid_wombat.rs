use crate::helpers::*;
use crate::ids::RABID_WOMBAT;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Rabid Wombat: Vigilance
// This creature gets +2/+2 for each Aura attached to it.
pub fn card() -> CardDefinition {
    let per_aura = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Aura").attached_to_this(),
            )),
            2,
        )
    };
    CardDefinition::creature(RABID_WOMBAT, "Rabid Wombat", "{2}{G}{G}", &["Wombat"], 0, 1)
        .with_keywords(&[Vigilance])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: per_aura(),
            toughness: per_aura(),
        }))
}
