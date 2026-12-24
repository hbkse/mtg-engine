use crate::helpers::*;
use crate::ids::BLIGHTSPEAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blightspeaker: {T}: Target player loses 1 life.
// {4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTSPEAKER,
        "Blightspeaker",
        "{1}{B}",
        &["Human", "Rebel", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            lose(1, PlayerRef::Target(0)),
        )
        .with_text("{T}: Target player loses 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .subtype("Rebel")
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Land,
                        CardType::Planeswalker,
                        CardType::Battle,
                    ])
                    .max_mana_value(3),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle."),
    )
}
