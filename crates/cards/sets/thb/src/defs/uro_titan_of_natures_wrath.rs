use crate::ids::URO_TITAN_OF_NATURES_WRATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Uro, Titan of Nature's Wrath: When Uro enters, sacrifice it unless it escaped.
// Whenever Uro enters or attacks, you gain 3 life and draw a card, then you may put a land card from your hand onto the battlefield.
// Escape—{G}{G}{U}{U}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URO_TITAN_OF_NATURES_WRATH,
        "Uro, Titan of Nature's Wrath",
        "{1}{G}{U}",
        &["Elder", "Giant"],
        6,
        6,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(Condition::escaped())),
            Effect::sacrifice(Objects::This),
        ))
        .with_text("When Uro enters, sacrifice it unless it escaped."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::gain_life(3),
                Effect::draw(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever Uro enters or attacks, you gain 3 life and draw a card, then you may put a land card from your hand onto the battlefield."),
    )
    .with_ability(Ability::escape("{G}{G}{U}{U}", 5))
}
