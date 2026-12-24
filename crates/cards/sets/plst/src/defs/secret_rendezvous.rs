use crate::ids::SECRET_RENDEZVOUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Secret Rendezvous: You and target opponent each draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SECRET_RENDEZVOUS, "Secret Rendezvous", "{1}{W}{W}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        ]),
    )
}
