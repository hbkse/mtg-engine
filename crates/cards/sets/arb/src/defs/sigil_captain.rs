use crate::helpers::*;
use crate::ids::SIGIL_CAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Sigil Captain: Whenever a creature you control enters, if that creature is 1/1, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    let one_one = || {
        ObjectFilter::creature()
            .min_power(1)
            .max_power(1)
            .min_toughness(1)
            .max_toughness(1)
    };
    CardDefinition::creature(SIGIL_CAPTAIN, "Sigil Captain", "{1}{G}{W}{W}", &["Rhino", "Soldier"], 3, 3).with_ability(
        Ability::triggered_if(
            Trigger::enters(creatures_you_control()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: one_one(),
            },
            vec![],
            put_counters(Objects::Triggering, CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("Whenever a creature you control enters, if that creature is 1/1, put two +1/+1 counters on it."),
    )
}
