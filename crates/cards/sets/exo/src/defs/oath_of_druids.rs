use crate::helpers::*;
use crate::ids::OATH_OF_DRUIDS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Oath of Druids: At the beginning of each player's upkeep, that player chooses target player who controls more creatures than they do and is their opponent. The first player may reveal cards from the top of their library until they reveal a creature card. If the first player does, that player puts that card onto the battlefield and all other cards revealed this way into their graveyard.
pub fn card() -> CardDefinition {
    let creatures = |whose| count(ObjectFilter::creature().controlled_by(whose));
    CardDefinition::enchantment(OATH_OF_DRUIDS, "Oath of Druids", "{1}{G}").with_ability(oath(
        "At the beginning of each player's upkeep, that player chooses target player who controls more creatures than they do and is their opponent. The first player may reveal cards from the top of their library until they reveal a creature card. If the first player does, that player puts that card onto the battlefield and all other cards revealed this way into their graveyard.",
        creatures(ControllerFilter::ThatPlayer),
        creatures(ControllerFilter::ActivePlayer),
        Effect::Optional {
            effect: Box::new(Effect::RevealUntil {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::Graveyard,
                count: None,
                choose: None,
            }),
        },
    ))
}
