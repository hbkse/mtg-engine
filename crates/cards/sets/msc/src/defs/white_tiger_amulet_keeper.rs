use crate::helpers::*;
use crate::ids::WHITE_TIGER_AMULET_KEEPER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// White Tiger, Amulet Keeper: {3}{G}, Exile this card from your graveyard: Draw a card. You may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHITE_TIGER_AMULET_KEEPER, "White Tiger, Amulet Keeper", "{1}{G}", &["Human", "Hero"], 3, 1)
        .legendary()
        .with_ability(graveyard_ability(
            vec![mana("{3}{G}"), Cost::ExileThis],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
            None,
            "{3}{G}, Exile this card from your graveyard: Draw a card. You may put a land card from your hand onto the battlefield.",
        ))
}
