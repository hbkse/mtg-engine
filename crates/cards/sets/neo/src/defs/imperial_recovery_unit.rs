use crate::helpers::*;
use crate::ids::IMPERIAL_RECOVERY_UNIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Imperial Recovery Unit: Whenever this Vehicle attacks, return target creature or Vehicle card with mana value 2 or less from your graveyard to your hand.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPERIAL_RECOVERY_UNIT, "Imperial Recovery Unit", "{2}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    creature_or_vehicle_card(FilterZone::Graveyard)
                        .you_control()
                        .max_mana_value(2),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Whenever this Vehicle attacks, return target creature or Vehicle card with mana value 2 or less from your graveyard to your hand."),
        )
        .with_ability(Ability::crew(2))
}
