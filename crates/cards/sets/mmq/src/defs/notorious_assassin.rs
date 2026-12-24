use crate::helpers::*;
use crate::ids::NOTORIOUS_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Notorious Assassin: {2}{B}, {T}, Discard a card: Destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOTORIOUS_ASSASSIN,
        "Notorious Assassin",
        "{3}{B}",
        &["Human", "Spellshaper", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("{2}{B}, {T}, Discard a card: Destroy target nonblack creature. It can't be regenerated."),
    )
}
