use crate::helpers::*;
use crate::ids::GIFT_OF_THE_VIPER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gift of the Viper: Put a +1/+1 counter, a reach counter, and a deathtouch counter on target creature. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIFT_OF_THE_VIPER, "Gift of the Viper", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter_on(Objects::Target(0)),
            put_counters(Objects::Target(0), named("reach"), 1),
            put_counters(Objects::Target(0), named("deathtouch"), 1),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
