use crate::ids::HEALING_HANDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Healing Hands: Target player gains 4 life.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEALING_HANDS, "Healing Hands", "{2}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(4),
            },
            Effect::draw(1),
        ]),
    )
}
