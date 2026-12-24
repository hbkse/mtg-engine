use crate::helpers::*;
use crate::ids::HONORED_HIERARCH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Honored Hierarch: Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// As long as this creature is renowned, it has vigilance and "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HONORED_HIERARCH,
        "Honored Hierarch",
        "{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::renown(1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self().renowned(true),
        ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self().renowned(true),
        ability: Box::new(Ability::tap_for_mana_of_choice(&ANY_COLOR)),
    }))
}
