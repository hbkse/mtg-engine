use crate::ids::WEIGHT_OF_MEMORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Weight of Memory: Draw three cards. Target player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WEIGHT_OF_MEMORY, "Weight of Memory", "{3}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        ]),
    )
}
