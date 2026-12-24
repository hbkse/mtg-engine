use crate::ids::THERMAL_FLUX;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thermal Flux: Choose one —
// • Target nonsnow permanent becomes snow until end of turn.
// • Target snow permanent isn't snow until end of turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    // Rule 603.7a: the delayed draw follows either mode.
    let draw_later = || Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1));
    let change = |changes: CharacteristicChanges| {
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(changes),
            ),
            draw_later(),
        ])
    };
    CardDefinition::instant(THERMAL_FLUX, "Thermal Flux", "{U}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_supertype(Supertype::Snow),
            )],
            // Rule 205.4b.
            change(CharacteristicChanges {
                add_supertypes: vec![Supertype::Snow],
                ..Default::default()
            }),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().supertype(Supertype::Snow),
            )],
            // Rule 205.4.
            change(CharacteristicChanges {
                lose_supertypes: vec![Supertype::Snow],
                ..Default::default()
            }),
        ),
    ])
}
