use crate::ids::AETTIR_AND_PRIWEN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aettir and Priwen: Equipped creature has base power and toughness X/X, where X is your life total.
// Equip {5}
pub fn card() -> CardDefinition {
    let life = || Amount::LifeOf(PlayerRef::Controller);
    CardDefinition::equipment(AETTIR_AND_PRIWEN, "Aettir and Priwen", "{6}", "{5}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_base_pt_amounts: Some((life(), life())),
                ..Default::default()
            },
        }))
}
