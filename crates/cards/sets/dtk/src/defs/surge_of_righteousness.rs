use crate::ids::SURGE_OF_RIGHTEOUSNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surge of Righteousness: Destroy target black or red creature that's attacking or blocking. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGE_OF_RIGHTEOUSNESS, "Surge of Righteousness", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .color(Color::Black)
                .color(Color::Red)
                .in_combat(),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
