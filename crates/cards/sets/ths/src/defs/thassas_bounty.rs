use crate::ids::THASSAS_BOUNTY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Thassa's Bounty: Draw three cards. Target player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THASSAS_BOUNTY, "Thassa's Bounty", "{5}{U}").spell(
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
