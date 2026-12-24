use crate::helpers::*;
use crate::ids::THE_ODD_ACORN_GANG;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Odd Acorn Gang: Reach, menace, trample
// Squirrels you control have "{T}: Target Squirrel gets +2/+2 and gains trample until end of turn. Activate only as a sorcery."
// Whenever one or more Squirrels you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    let squirrel = || ObjectFilter::permanent().subtype("Squirrel");
    CardDefinition::creature(
        THE_ODD_ACORN_GANG,
        "The Odd Acorn Gang",
        "{3}{B}{G}",
        &["Squirrel", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Menace, Keyword::Trample])
    .with_ability(have(
        squirrel().you_control(),
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(squirrel())],
            Effect::seq(vec![
                Effect::pump(Objects::Target(0), 2, 2),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text("{T}: Target Squirrel gets +2/+2 and gains trample until end of turn. Activate only as a sorcery."),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(squirrel().you_control()),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more Squirrels you control deal combat damage to a player, draw a card."),
    )
}
