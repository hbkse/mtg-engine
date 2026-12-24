use crate::ids::DONATELLOS_SCIENCE_LESSON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Donatello's Science Lesson: Tap up to two target creatures. Up to two target players each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        DONATELLOS_SCIENCE_LESSON,
        "Donatello's Science Lesson",
        "{2}{U}",
    )
    .spell(
        vec![
            TargetSpec::creature().up_to(Amount::Fixed(2)),
            TargetSpec::player().up_to(Amount::Fixed(2)),
        ],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            Effect::DrawCards {
                player: PlayerRef::EachTargetPlayer,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
