use crate::helpers::*;
use crate::ids::GRISLY_RITUAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Grisly Ritual: Destroy target creature or planeswalker. Create two Blood tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRISLY_RITUAL, "Grisly Ritual", "{5}{B}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            create_blood(Amount::Fixed(2)),
        ]),
    )
}
