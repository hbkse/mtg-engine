use crate::helpers::*;
use crate::ids::BHAAL_LORD_OF_MURDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bhaal, Lord of Murder: As long as your life total is less than or equal to half your starting life total, Bhaal has indestructible.
// Whenever another nontoken creature you control dies, put a +1/+1 counter on target creature and goad it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BHAAL_LORD_OF_MURDER, "Bhaal, Lord of Murder", "{2}{B}{R}{G}", &["God"], 4, 4)
        .legendary()
        .with_ability(indestructible_at_half_life())
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other().token(false)),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    plus_one_counter(Objects::Target(0)),
                    Effect::goad(Objects::Target(0)),
                ]),
            )
            .with_text("Whenever another nontoken creature you control dies, put a +1/+1 counter on target creature and goad it."),
        )
}
