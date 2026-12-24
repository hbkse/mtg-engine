use crate::ids::BARGAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bargain: Target opponent draws a card.
// You gain 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BARGAIN, "Bargain", "{2}{W}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
            Effect::gain_life(7),
        ]),
    )
}
