use crate::helpers::*;
use crate::ids::DAWNSTRIDER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dawnstrider: {G}, {T}, Discard a card: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNSTRIDER,
        "Dawnstrider",
        "{1}{G}",
        &["Dryad", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn, covering creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
        )
        .with_text(
            "{G}, {T}, Discard a card: Prevent all combat damage that would be dealt this turn.",
        ),
    )
}
