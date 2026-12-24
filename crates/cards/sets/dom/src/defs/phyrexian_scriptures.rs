use crate::helpers::*;
use crate::ids::PHYREXIAN_SCRIPTURES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Scriptures: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Put a +1/+1 counter on up to one target creature. That creature becomes an artifact in addition to its other types.
// II — Destroy all nonartifact creatures.
// III — Exile all opponents' graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::saga(PHYREXIAN_SCRIPTURES, "Phyrexian Scriptures", "{2}{B}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    plus_one_counter(Objects::Target(0)),
                    // Rule 611.2a: no duration, so it lasts indefinitely.
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Artifact],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("I — Put a +1/+1 counter on up to one target creature. That creature becomes an artifact in addition to its other types."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().not_type(CardType::Artifact),
                )),
            )
            .with_text("II — Destroy all nonartifact creatures."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().opponent_controls(),
                )),
            )
            .with_text("III — Exile all opponents' graveyards."),
        )
}
