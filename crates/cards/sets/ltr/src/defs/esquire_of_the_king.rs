use crate::helpers::*;
use crate::ids::ESQUIRE_OF_THE_KING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Esquire of the King: {4}{W}, {T}: Creatures you control get +1/+1 until end of turn. This ability costs {2} less to activate if you control a legendary creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ESQUIRE_OF_THE_KING, "Esquire of the King", "{W}", &["Human", "Soldier"], 1, 1).with_ability(
    Ability::Activated(ActivatedAbility {
        costs_less: Some(Amount::IfElse {
            condition: Box::new(you_control_one(
                creatures_you_control().supertype(Supertype::Legendary),
            )),
            then: Box::new(Amount::Fixed(2)),
            otherwise: Box::new(Amount::Fixed(0)),
        }),
        ..ActivatedAbility::new(vec![mana("{4}{W}"), Cost::Tap], vec![], pump_team(1, 1))
    })
    .with_text("{4}{W}, {T}: Creatures you control get +1/+1 until end of turn. This ability costs {2} less to activate if you control a legendary creature."),
)
}
