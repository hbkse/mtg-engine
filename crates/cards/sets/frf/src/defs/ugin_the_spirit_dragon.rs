use crate::helpers::*;
use crate::ids::UGIN_THE_SPIRIT_DRAGON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ugin, the Spirit Dragon: +2: Ugin deals 3 damage to any target.
// −X: Exile each permanent with mana value X or less that's one or more colors.
// −10: You gain 7 life, draw seven cards, then put up to seven permanent cards from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        UGIN_THE_SPIRIT_DRAGON,
        "Ugin, the Spirit Dragon",
        "{8}",
        "Ugin",
        7,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(2, vec![TargetSpec::any_target()], Effect::damage(3, 0))
            .with_text("+2: Ugin deals 3 damage to any target."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![],
            // "One or more colors": any of the five (the color predicate is
            // "at least one of").
            Effect::exile(Objects::Matching(
                ObjectFilter::permanent()
                    .max_mana_value_amount(Amount::X)
                    .color(Color::White)
                    .color(Color::Blue)
                    .color(Color::Black)
                    .color(Color::Red)
                    .color(Color::Green),
            )),
        )
        .with_text("−X: Exile each permanent with mana value X or less that's one or more colors."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::seq(vec![
                Effect::gain_life(7),
                Effect::draw(7),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: permanent_card(FilterZone::Hand),
                    min: 0,
                    max: 7,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("−10: You gain 7 life, draw seven cards, then put up to seven permanent cards from your hand onto the battlefield."),
    )
}
