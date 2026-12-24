use crate::helpers::*;
use crate::ids::YOUR_FATE_ENDS_HERE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Your Fate Ends Here: Destroy target creature or planeswalker with mana value 3 or greater. Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YOUR_FATE_ENDS_HERE, "Your Fate Ends Here", "{2}{W}").spell(
        vec![TargetSpec::object(
            creature_or_planeswalker().min_mana_value(3),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::surveil(1),
        ]),
    )
}
