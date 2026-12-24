use crate::helpers::*;
use crate::ids::SWORDSMANS_STEEL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Swordsman's Steel: When this Equipment enters, draw a card for each Equipment you control.
// Equipped creature gets +2/+2 for each Equipment you control.
// Equip {3}
pub fn card() -> CardDefinition {
    let equipment_you_control = || count(equipment().you_control());
    let bonus = || Amount::Scaled(Box::new(equipment_you_control()), 2);
    CardDefinition::artifact(SWORDSMANS_STEEL, "Swordsman's Steel", "{4}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::when_enters(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: equipment_you_control(),
            })
            .with_text("When this Equipment enters, draw a card for each Equipment you control."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: bonus(),
            toughness: bonus(),
        }))
        .with_ability(Ability::equip("{3}"))
}
