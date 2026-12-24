use crate::helpers::*;
use crate::ids::ARCLIGHT_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Arclight Phoenix: Flying, haste
// At the beginning of combat on your turn, if you've cast three or more instant and sorcery spells this turn, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCLIGHT_PHOENIX,
        "Arclight Phoenix",
        "{3}{R}",
        &["Phoenix"],
        3,
        2,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        // Rule 113.6k: it works from the graveyard; 603.4: an intervening "if".
        Ability::triggered_from_graveyard(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Some(Condition::AmountAtLeast {
                amount: Amount::spells_cast_this_turn(instant_or_sorcery_spell()),
                n: 3,
            }),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("At the beginning of combat on your turn, if you've cast three or more instant and sorcery spells this turn, return this card from your graveyard to the battlefield."),
    )
}
