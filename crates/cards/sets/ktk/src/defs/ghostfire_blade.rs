use crate::ids::GHOSTFIRE_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::*;

// Ghostfire Blade: Equipped creature gets +2/+2.
// Equip {3}
// This Equipment's equip ability costs {2} less to activate if it targets a colorless creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GHOSTFIRE_BLADE, "Ghostfire Blade", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::EquipCostsLess {
            cost: ManaCost::parse("{3}").unwrap(),
            less: Amount::IfElse {
                condition: Box::new(Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().colorless(),
                }),
                then: Box::new(Amount::Fixed(2)),
                otherwise: Box::new(Amount::Fixed(0)),
            },
        })
}
