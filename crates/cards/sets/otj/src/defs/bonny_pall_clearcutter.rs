use crate::helpers::*;
use crate::ids::BONNY_PALL_CLEARCUTTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bonny Pall, Clearcutter: Reach
// When Bonny Pall enters, create Beau, a legendary blue Ox creature token with "Beau's power and toughness are each equal to the number of lands you control."
// Whenever you attack, draw a card, then you may put a land card from your hand or graveyard onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONNY_PALL_CLEARCUTTER,
        "Bonny Pall, Clearcutter",
        "{3}{G}{U}{U}",
        &["Giant", "Scout"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("otj", token_ids::BEAU), 1))
            .with_text("When Bonny Pall enters, create Beau, a legendary blue Ox creature token with \"Beau's power and toughness are each equal to the number of lands you control.\""),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandAndGraveyard,
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever you attack, draw a card, then you may put a land card from your hand or graveyard onto the battlefield."),
    )
}
