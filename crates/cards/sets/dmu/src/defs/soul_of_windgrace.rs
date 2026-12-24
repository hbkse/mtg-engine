use crate::helpers::*;
use crate::ids::SOUL_OF_WINDGRACE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Soul of Windgrace: Whenever Soul of Windgrace enters or attacks, you may put a land card from a graveyard onto the battlefield tapped under your control.
// {G}, Discard a land card: You gain 3 life.
// {1}{R}, Discard a land card: Draw a card.
// {2}{B}, Discard a land card: Soul of Windgrace gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    let land_card = || ObjectFilter::card_in_hand().with_type(CardType::Land);
    CardDefinition::creature(
        SOUL_OF_WINDGRACE,
        "Soul of Windgrace",
        "{1}{B}{R}{G}",
        &["Cat", "Avatar"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                // "May": none is a legal choice.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
            ]),
        )
        .with_text("Whenever Soul of Windgrace enters or attacks, you may put a land card from a graveyard onto the battlefield tapped under your control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::DiscardMatching(land_card())],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("{G}, Discard a land card: You gain 3 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::DiscardMatching(land_card())],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{R}, Discard a land card: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::DiscardMatching(land_card())],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("{2}{B}, Discard a land card: Soul of Windgrace gains indestructible until end of turn. Tap it."),
    )
}
