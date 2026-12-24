use crate::ids::DRAGONFIRE_BLADE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Dragonfire Blade: Equipped creature gets +2/+2 and has hexproof from monocolored.
// Equip {4}. This ability costs {1} less to activate for each color of the creature it targets.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGONFIRE_BLADE, "Dragonfire Blade", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        // Rule 702.11d: hexproof from monocolored (one color, 105.2a).
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::HexproofFrom(
                ObjectFilter::in_zone(FilterZone::Any)
                    .with(Predicate::Color(Color::ALL.to_vec()))
                    .with(Predicate::Not(Box::new(Predicate::Multicolored))),
            )),
        }))
        .with_ability(Ability::EquipCostsLess {
            cost: ManaCost::parse("{4}").unwrap(),
            less: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ColorCount,
            },
        })
}
