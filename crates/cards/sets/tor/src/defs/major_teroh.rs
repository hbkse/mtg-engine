use crate::helpers::*;
use crate::ids::MAJOR_TEROH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Major Teroh: Flying
// {3}{W}{W}, Sacrifice Major Teroh: Exile all black creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAJOR_TEROH,
        "Major Teroh",
        "{3}{W}",
        &["Bird", "Soldier"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::exile(Objects::Matching(
                ObjectFilter::creature().color(Color::Black),
            )),
        )
        .with_text("{3}{W}{W}, Sacrifice Major Teroh: Exile all black creatures."),
    )
}
