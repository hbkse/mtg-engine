use crate::helpers::*;
use crate::ids::OATH_OF_GHOULS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Oath of Ghouls: At the beginning of each player's upkeep, that player chooses target player whose graveyard has fewer creature cards in it than their graveyard does and is their opponent. The first player may return a creature card from their graveyard to their hand.
pub fn card() -> CardDefinition {
    let creature_cards = |whose| {
        count(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .controlled_by(whose),
        )
    };
    CardDefinition::enchantment(OATH_OF_GHOULS, "Oath of Ghouls", "{1}{B}").with_ability(oath(
        "At the beginning of each player's upkeep, that player chooses target player whose graveyard has fewer creature cards in it than their graveyard does and is their opponent. The first player may return a creature card from their graveyard to their hand.",
        creature_cards(ControllerFilter::ActivePlayer),
        creature_cards(ControllerFilter::ThatPlayer),
        Effect::ChooseCards {
            chooser: PlayerRef::Triggering,
            from: CardSource::GraveyardOf(PlayerRef::Triggering),
            filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Stay,
            together: vec![],
        },
    ))
}
