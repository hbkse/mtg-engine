use crate::ids::SAGE_OF_LAT_NAM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sage of Lat-Nam: {T}, Sacrifice an artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_LAT_NAM,
        "Sage of Lat-Nam",
        "{1}{U}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(Artifact)),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Sacrifice an artifact: Draw a card."),
    )
}
