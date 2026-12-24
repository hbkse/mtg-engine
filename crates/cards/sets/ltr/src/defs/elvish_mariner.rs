use crate::helpers::*;
use crate::ids::ELVISH_MARINER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elvish Mariner: Whenever this creature attacks, scry 1.
// Whenever you scry, tap up to X target nonland permanents, where X is the number of cards looked at while scrying this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVISH_MARINER, "Elvish Mariner", "{2}{U}", &["Elf", "Pilot"], 3, 2)
        .with_ability(
            Ability::when_attacks(Effect::scry(1))
                .with_text("Whenever this creature attacks, scry 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::scries(Who::You),
                vec![TargetSpec::object(nonland_permanent()).up_to(Amount::EventAmount)],
                Effect::Tap(Objects::EachTarget),
            )
            .with_text("Whenever you scry, tap up to X target nonland permanents, where X is the number of cards looked at while scrying this way."),
        )
}
