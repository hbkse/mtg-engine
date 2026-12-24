use crate::helpers::*;
use crate::ids::KOLL_THE_FORGEMASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Koll, the Forgemaster: Whenever another nontoken creature you control dies, if it was enchanted or equipped, return it to its owner's hand.
// Creature tokens you control that are enchanted or equipped get +1/+1.
pub fn card() -> CardDefinition {
    let adorned = || {
        vec![
            ObjectFilter::creature().enchanted(true),
            ObjectFilter::creature().equipped(true),
        ]
    };
    CardDefinition::creature(
        KOLL_THE_FORGEMASTER,
        "Koll, the Forgemaster",
        "{R}{W}",
        &["Dwarf", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        // Rule 603.10a: judged as it last existed.
        Ability::triggered(
            Trigger::dies(
                creatures_you_control()
                    .other()
                    .token(false)
                    .any_of(adorned()),
            ),
            vec![],
            Effect::ReturnToHand(Objects::Triggering),
        )
        .with_text("Whenever another nontoken creature you control dies, if it was enchanted or equipped, return it to its owner's hand."),
    )
    .with_ability(Ability::anthem(
        creatures_you_control().token(true).any_of(adorned()),
        1,
        1,
    ))
}
