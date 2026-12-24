use crate::ids::SANDSKIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sandskin: Enchant creature
// Prevent all combat damage that would be dealt to and dealt by enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SANDSKIN, "Sandskin", "{2}{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: Some(ObjectFilter::attached()),
            to_player: None,
            from: None,
            amount: PreventionAmount::All,
            then: None,
        }))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::attached()),
            amount: PreventionAmount::All,
            then: None,
        }))
}
