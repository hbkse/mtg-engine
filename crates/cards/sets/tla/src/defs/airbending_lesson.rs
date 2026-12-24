use crate::ids::AIRBENDING_LESSON;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Airbending Lesson: Airbend target nonland permanent. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AIRBENDING_LESSON, "Airbending Lesson", "{2}{W}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Land),
            )],
            Effect::seq(vec![Effect::airbend(Objects::Target(0)), Effect::draw(1)]),
        )
}
