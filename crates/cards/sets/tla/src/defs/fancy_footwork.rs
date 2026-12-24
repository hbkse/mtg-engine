use crate::ids::FANCY_FOOTWORK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fancy Footwork: Untap one or two target creatures. They each get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FANCY_FOOTWORK, "Fancy Footwork", "{2}{W}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Untap(Objects::EachTarget),
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
            ]),
        )
}
