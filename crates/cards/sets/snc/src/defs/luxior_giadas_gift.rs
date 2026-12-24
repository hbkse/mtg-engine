use crate::ids::LUXIOR_GIADAS_GIFT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Luxior, Giada's Gift: Equipped creature gets +1/+1 for each counter on it.
// Equipped permanent isn't a planeswalker and is a creature in addition to its other types. (Loyalty abilities can still be activated.)
// Equip planeswalker {1}
// Equip {3}
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::Attached,
        what: Quantity::TotalCounters,
    };
    CardDefinition::equipment(LUXIOR_GIADAS_GIFT, "Luxior, Giada's Gift", "{1}", "{3}")
        .legendary()
        // Rule 613.4c: counters of every kind on it (122.1).
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: counters(),
            toughness: counters(),
        }))
        // Rule 613.1d: it loses the planeswalker type (and its planeswalker
        // types, 205.1a) and gains the creature type; its loyalty abilities
        // stay (606.3 doesn't ask for a planeswalker).
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                lose_types: vec![CardType::Planeswalker],
                ..Default::default()
            },
        }))
        .with_ability(Ability::equip_planeswalker("{1}"))
}
