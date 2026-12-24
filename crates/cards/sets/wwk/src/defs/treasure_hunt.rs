use crate::ids::TREASURE_HUNT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Treasure Hunt: Reveal cards from the top of your library until you reveal a nonland card, then put all cards revealed this way into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TREASURE_HUNT, "Treasure Hunt", "{1}{U}").spell(
        vec![],
        Effect::RevealUntil {
            player: PlayerRef::Controller,
            filter: ObjectFilter::card_in_library().not_type(CardType::Land),
            destination: CardDestination::Hand,
            rest: RestDestination::Hand,
            count: None,
            choose: None,
        },
    )
}
