use crate::ids::INCITE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Incite: Target creature becomes red until end of turn and attacks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INCITE, "Incite", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 613.1e: a color-changing effect.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Red]),
                    ..Default::default()
                }),
            ),
            // Rule 508.1d: a requirement for this turn.
            Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
        ]),
    )
}
