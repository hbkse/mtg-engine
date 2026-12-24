use crate::helpers::*;
use crate::ids::PHANTOM_TRAIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Phantom Train: Trample
// Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle. It becomes a Spirit artifact creature in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHANTOM_TRAIN, "Phantom Train", "{3}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(artifact_or_creature().other())],
                vec![],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::This),
                    // Rule 301.7: a Vehicle becomes an artifact creature; it
                    // is a Spirit in addition to its other types.
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Spirit".into()],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle. It becomes a Spirit artifact creature in addition to its other types until end of turn."),
        )
}
