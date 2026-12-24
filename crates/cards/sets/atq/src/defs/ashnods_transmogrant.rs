use crate::helpers::*;
use crate::ids::ASHNODS_TRANSMOGRANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashnod's Transmogrant: {T}, Sacrifice this artifact: Put a +1/+1 counter on target nonartifact creature. That creature becomes an artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ASHNODS_TRANSMOGRANT, "Ashnod's Transmogrant", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().not_type(Artifact))],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                // Rule 611.2a: no duration stated, so it lasts until the
                // end of the game (for this object, 400.7).
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![Artifact],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("{T}, Sacrifice this artifact: Put a +1/+1 counter on target nonartifact creature. That creature becomes an artifact in addition to its other types."),
    )
}
