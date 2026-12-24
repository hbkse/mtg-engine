use crate::ids::SOKKAS_HAIKU;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sokka's Haiku: Counter target spell.
// Draw a card, then mill three cards.
// Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOKKAS_HAIKU, "Sokka's Haiku", "{3}{U}{U}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![
                TargetSpec::spell(),
                TargetSpec::object(ObjectFilter::permanent().with_type(Land)),
            ],
            Effect::seq(vec![
                Effect::counter(0),
                Effect::draw(1),
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::Untap(Objects::Target(1)),
            ]),
        )
}
