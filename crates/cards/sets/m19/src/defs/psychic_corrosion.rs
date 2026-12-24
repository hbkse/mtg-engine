use crate::ids::PSYCHIC_CORROSION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Psychic Corrosion: Whenever you draw a card, each opponent mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PSYCHIC_CORROSION, "Psychic Corrosion", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::Mill {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever you draw a card, each opponent mills two cards."),
    )
}
