use crate::ids::MIND_FUNERAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mind Funeral: Target opponent reveals cards from the top of their library until four land cards are revealed. That player puts all cards revealed this way into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_FUNERAL, "Mind Funeral", "{1}{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::RevealUntil {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            destination: CardDestination::Graveyard,
            rest: RestDestination::Graveyard,
            count: Some(Amount::Fixed(4)),
            choose: None,
        },
    )
}
