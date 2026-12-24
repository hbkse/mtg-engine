use crate::helpers::*;
use crate::ids::LILIANAS_ELITE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Liliana's Elite: This creature gets +1/+1 for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    let n = || count(creature_card_in_your_graveyard());
    CardDefinition::creature(
        LILIANAS_ELITE,
        "Liliana's Elite",
        "{2}{B}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: n(),
        toughness: n(),
    }))
}
