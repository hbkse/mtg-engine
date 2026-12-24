use crate::helpers::*;
use crate::ids::SETTLE_THE_SCORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Settle the Score: Exile target creature. Put two loyalty counters on a planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SETTLE_THE_SCORE, "Settle the Score", "{2}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Ruling: the planeswalker is chosen as the spell resolves.
            Effect::choose_objects(PlayerRef::Controller, planeswalkers_you_control(), 1)
                .named("chosen"),
            put_counters(Objects::named("chosen"), CounterKind::Loyalty, 2),
        ]),
    )
}
