use crate::helpers::*;
use crate::ids::BASRIS_LIEUTENANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Basri's Lieutenant: Vigilance, protection from multicolored
// When this creature enters, put a +1/+1 counter on target creature you control.
// Whenever this creature or another creature you control dies, if it had a +1/+1 counter on it, create a 2/2 white Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASRIS_LIEUTENANT,
        "Basri's Lieutenant",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).multicolored(),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(
        // Rule 603.10a: judged as the creature last existed on the
        // battlefield, counters included.
        Ability::triggered(
            Trigger::dies(
                this_or(creatures_you_control()).with_counter(CounterKind::PlusOnePlusOne),
            ),
            vec![],
            Effect::create_tokens(token("m21", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
        )
        .with_text("Whenever this creature or another creature you control dies, if it had a +1/+1 counter on it, create a 2/2 white Knight creature token with vigilance."),
    )
}
