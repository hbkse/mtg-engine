use crate::helpers::*;
use crate::ids::PICNIC_RUINER_STOLEN_GOODIES;
use mtg_engine_core::ability::Keyword::DoubleStrike;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Picnic Ruiner: Whenever this creature attacks while you control a creature with power 4 or greater, this creature gains double strike until end of turn.
// // Stolen Goodies: Distribute three +1/+1 counters among any number of target creatures you control. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PICNIC_RUINER_STOLEN_GOODIES,
        "Picnic Ruiner",
        "{1}{R}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2: "attacks while ..." is part of the trigger event,
            // checked only as it attacks (not again on resolution).
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: you_control_one(ObjectFilter::creature().you_control().min_power(4)),
            },
            vec![],
            Effect::gain_keyword(Objects::This, DoubleStrike),
        )
        .with_text("Whenever this creature attacks while you control a creature with power 4 or greater, this creature gains double strike until end of turn."),
    )
    .with_adventure(
        CardDefinition::sorcery(PICNIC_RUINER_STOLEN_GOODIES, "Stolen Goodies", "{3}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature().you_control().divided(3)],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            ),
    )
}
