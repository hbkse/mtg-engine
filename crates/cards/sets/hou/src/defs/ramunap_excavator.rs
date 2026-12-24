use crate::ids::RAMUNAP_EXCAVATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Ramunap Excavator: You may play lands from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMUNAP_EXCAVATOR,
        "Ramunap Excavator",
        "{2}{G}",
        &["Snake", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Land),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
