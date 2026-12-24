use crate::helpers::*;
use crate::ids::WARGLING;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wargling: Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater, until end of turn, this creature gets +1/+0 and creatures you control gain trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARGLING, "Wargling", "{1}{G}", &["Wolf"], 2, 2).with_ability(
        Ability::triggered(
            // Rule 603.2: "while" is part of the trigger event.
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: ferocious(),
            },
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            ]),
        )
        .with_text("Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater, until end of turn, this creature gets +1/+0 and creatures you control gain trample."),
    )
}
