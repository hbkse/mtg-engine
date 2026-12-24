use crate::ids::URZAS_ARMOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Urza's Armor: If a source would deal damage to you, prevent 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URZAS_ARMOR, "Urza's Armor", "{6}").with_ability(Ability::Static(
        mtg_engine_core::ability::StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(mtg_engine_core::ability::Who::You),
            from: None,
            amount: mtg_engine_core::ability::PreventionAmount::N(
                mtg_engine_core::effect::Amount::Fixed(1),
            ),
            then: None,
        },
    ))
}
