use crate::ids::SOUL_DIVINER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Soul Diviner: {T}, Remove a counter from an artifact, creature, land, or planeswalker you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_DIVINER,
        "Soul Diviner",
        "{U}{B}",
        &["Zombie", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::remove_counters_from(ObjectFilter::permanent()
                        .any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Land,
                            CardType::Planeswalker,
                        ])
                        .you_control(), None, 1),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Remove a counter from an artifact, creature, land, or planeswalker you control: Draw a card."),
    )
}
