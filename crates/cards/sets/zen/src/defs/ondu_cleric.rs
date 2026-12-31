use crate::helpers::*;
use crate::ids::ONDU_CLERIC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ondu Cleric: Whenever this creature or another Ally you control enters, you may gain life equal to the number of Allies you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONDU_CLERIC,
        "Ondu Cleric",
        "{1}{W}",
        &["Kor", "Cleric", "Ally"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(ObjectFilter::permanent().you_control().subtype("Ally")),
                }),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may gain life equal to the number of Allies you control."),
    )
}
