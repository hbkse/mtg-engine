use crate::ids::RISE_OF_EXTUS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rise of Extus: Exile target creature. Exile up to one target instant or sorcery card from a graveyard.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISE_OF_EXTUS, "Rise of Extus", "{4}{W/B}{W/B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]),
            )
            .optional(),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::exile(Objects::Target(1)),
            Effect::learn(),
        ]),
    )
}
