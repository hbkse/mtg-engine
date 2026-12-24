use crate::ids::GLIMPSE_OF_NATURE;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Glimpse of Nature: Whenever you cast a creature spell this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLIMPSE_OF_NATURE, "Glimpse of Nature", "{G}").spell(
        vec![],
        Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Creature),
            ))),
            Effect::draw(1),
        ),
    )
}
