use crate::helpers::*;
use crate::ids::SELVALA_EXPLORER_RETURNED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Selvala, Explorer Returned: Parley — {T}: Each player reveals the top card of their library. For each nonland card revealed this way, add {G} and you gain 1 life. Then each player draws a card. (Activate only as an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELVALA_EXPLORER_RETURNED,
        "Selvala, Explorer Returned",
        "{1}{G}{W}",
        &["Elf", "Scout"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        // Not a mana ability (rule 605.1a: it moves cards from libraries), so
        // it's activated like any other: only as an instant.
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            parley(|nonland| {
                Effect::seq(vec![
                    Effect::produce(ManaProduce::ChoiceCounted {
                        options: vec![ManaType::Green],
                        count: nonland.clone(),
                    }),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: nonland,
                    },
                ])
            }),
        )
        .with_text("Parley — {T}: Each player reveals the top card of their library. For each nonland card revealed this way, add {G} and you gain 1 life. Then each player draws a card. (Activate only as an instant.)"),
    )
}
