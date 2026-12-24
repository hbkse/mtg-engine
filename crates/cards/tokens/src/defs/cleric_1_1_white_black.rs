use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A 1/1 white and black Cleric creature token with "{3}{W}{B}{B}, {T},
/// Sacrifice this creature: Return a card named Deathpact Angel from your
/// graveyard to the battlefield."
pub fn token() -> CardDefinition {
    creature("Cleric", &[Color::White, Color::Black], &["Cleric"], 1, 1).with_ability(
        Ability::activated(
            vec![
                crate::helpers::mana("{3}{W}{B}{B}"),
                Cost::Tap,
                Cost::SacrificeThis,
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .named("Deathpact Angel")
                    .you_own(),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("{3}{W}{B}{B}, {T}, Sacrifice this creature: Return a card named Deathpact Angel from your graveyard to the battlefield."),
    )
}
