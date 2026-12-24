use crate::helpers::*;
use crate::ids::ULTIMA_WEAPON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ultima Weapon: Whenever equipped creature attacks, destroy target creature an opponent controls.
// Equipped creature gets +7/+7.
// Equip {7}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ULTIMA_WEAPON, "Ultima Weapon", "{7}", "{7}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::object(opponents_creature())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text(
                "Whenever equipped creature attacks, destroy target creature an opponent controls.",
            ),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 7, 7))
}
