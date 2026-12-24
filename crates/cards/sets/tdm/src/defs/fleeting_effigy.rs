use crate::helpers::*;
use crate::ids::FLEETING_EFFIGY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Fleeting Effigy: Haste
// At the beginning of your end step, return this creature to its owner's hand.
// {2}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEETING_EFFIGY,
        "Fleeting Effigy",
        "{R}",
        &["Elemental"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of your end step, return this creature to its owner's hand."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{2}{R}: This creature gets +2/+0 until end of turn."),
    )
}
