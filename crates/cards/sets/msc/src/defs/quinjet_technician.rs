use crate::helpers::*;
use crate::ids::QUINJET_TECHNICIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};

// Quinjet Technician: {T}: Add {R}.
// {T}: Add {R}{R}. Spend this mana only to activate power-up abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUINJET_TECHNICIAN,
        "Quinjet Technician",
        "{1}{R}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Red))
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Red; 2]),
        // Rules 106.6, 702.193a.
        restriction: Some(ManaRestriction::only_power_up_abilities()),
        rider: None,
        persistent: false,
    }))
}
