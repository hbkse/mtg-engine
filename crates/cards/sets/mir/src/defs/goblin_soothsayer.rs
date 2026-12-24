use crate::helpers::*;
use crate::ids::GOBLIN_SOOTHSAYER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Goblin Soothsayer: {R}, {T}, Sacrifice a Goblin: Red creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SOOTHSAYER,
        "Goblin Soothsayer",
        "{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin").you_control()),
            ],
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().color(Color::Red)),
                1,
                1,
            ),
        )
        .with_text("{R}, {T}, Sacrifice a Goblin: Red creatures get +1/+1 until end of turn."),
    )
}
