use crate::helpers::*;
use crate::ids::GRETCHEN_TITCHWILLOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Gretchen Titchwillow: {2}{G}{U}: Draw a card. You may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRETCHEN_TITCHWILLOW,
        "Gretchen Titchwillow",
        "{G}{U}",
        &["Halfling", "Druid"],
        0,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}{U}")],
            vec![],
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
        )
        .with_text(
            "{2}{G}{U}: Draw a card. You may put a land card from your hand onto the battlefield.",
        ),
    )
}
