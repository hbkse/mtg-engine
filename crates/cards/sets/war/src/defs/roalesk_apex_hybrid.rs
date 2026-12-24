use crate::helpers::*;
use crate::ids::ROALESK_APEX_HYBRID;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Roalesk, Apex Hybrid: Flying, trample
// When Roalesk enters, put two +1/+1 counters on another target creature you control.
// When Roalesk dies, proliferate, then proliferate again.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROALESK_APEX_HYBRID,
        "Roalesk, Apex Hybrid",
        "{2}{G}{G}{U}",
        &["Human", "Mutant"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_one(Objects::Target(0), 2),
        )
        .with_text("When Roalesk enters, put two +1/+1 counters on another target creature you control."),
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![Effect::Proliferate, Effect::Proliferate]))
            .with_text("When Roalesk dies, proliferate, then proliferate again. (Choose any number of permanents and/or players, then give each another counter of each kind already there. Then do it again.)"),
    )
}
