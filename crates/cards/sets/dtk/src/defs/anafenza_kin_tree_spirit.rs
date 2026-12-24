use crate::ids::ANAFENZA_KIN_TREE_SPIRIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Anafenza, Kin-Tree Spirit: Whenever another nontoken creature you control enters, bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANAFENZA_KIN_TREE_SPIRIT,
        "Anafenza, Kin-Tree Spirit",
        "{W}{W}",
        &["Spirit", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().token(false).other()),
            vec![],
            Effect::bolster(Amount::Fixed(1)),
        )
        .with_text("Whenever another nontoken creature you control enters, bolster 1."),
    )
}
