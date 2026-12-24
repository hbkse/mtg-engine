use crate::helpers::*;
use crate::ids::MAJESTIC_METAMORPHOSIS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Majestic Metamorphosis: Until end of turn, target artifact or creature becomes a 4/4 Angel artifact creature and gains flying.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAJESTIC_METAMORPHOSIS, "Majestic Metamorphosis", "{2}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            // Rule 205.1b: "becomes a [creature type] artifact creature" keeps
            // its other types and subtypes; only its creature types are
            // replaced (205.1a).
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Artifact, CardType::Creature],
                    set_subtypes: Some(strings(&["Angel"])),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Fixed(4),
                Amount::Fixed(4),
                true,
            ),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::draw(1),
        ]),
    )
}
