use crate::ids::TURNABOUT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Turnabout: Choose artifact, creature, or land. Tap all untapped permanents of the chosen type target player controls, or untap all tapped permanents of that type that player controls.
pub fn card() -> CardDefinition {
    let theirs = |t: CardType, tapped: bool| {
        Objects::Matching(
            ObjectFilter::permanent()
                .with_type(t)
                .tapped(tapped)
                .controlled_by_target(0),
        )
    };
    CardDefinition::instant(TURNABOUT, "Turnabout", "{2}{U}{U}")
        // Rule 608.2d: the type, and tapping or untapping, are chosen as it resolves.
        .spell(
            vec![TargetSpec::player()],
            Effect::ChoiceOf(
                [CardType::Artifact, CardType::Creature, CardType::Land]
                    .into_iter()
                    .flat_map(|t| {
                        [
                            Effect::Tap(theirs(t, false)),
                            Effect::Untap(theirs(t, true)),
                        ]
                    })
                    .collect(),
            ),
        )
}
