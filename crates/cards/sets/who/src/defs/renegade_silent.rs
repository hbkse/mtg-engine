use crate::helpers::opponents_creature;
use crate::ids::RENEGADE_SILENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Renegade Silent: At the beginning of your end step, goad up to one target creature you don't control and put a +1/+1 counter on this creature. This creature phases out. (Treat it and anything attached to it as though they don't exist until your next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RENEGADE_SILENT, "Renegade Silent", "{3}{U}", &["Alien", "Horror"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(opponents_creature()).optional()],
            Effect::seq(vec![
                Effect::goad(Objects::Target(0)),
                Effect::plus_one_counters_on_self(1),
                Effect::phase_out(Objects::This),
            ]),
        )
        .with_text("At the beginning of your end step, goad up to one target creature you don't control and put a +1/+1 counter on this creature. This creature phases out."),
    )
}
