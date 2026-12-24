use crate::ids::VISION_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vision Charm: Choose one —
// • Target player mills four cards.
// • Choose a land type and a basic land type. Each land of the first chosen type becomes the second chosen type until end of turn.
// • Target artifact phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VISION_CHARM, "Vision Charm", "{U}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::ChooseLandType,
                Effect::ChooseSecondBasicLandType,
                Effect::until_end_of_turn(
                    Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .chosen_type(),
                    ),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_second_chosen_type: true,
                        ..Default::default()
                    }),
                ),
            ]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::phase_out(Objects::Target(0)),
        ),
    ])
}
