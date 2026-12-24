use crate::helpers::*;
use crate::ids::CAPTIVE_AUDIENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Captive Audience: This enchantment enters under the control of an opponent of your choice.
// At the beginning of your upkeep, choose one that hasn't been chosen —
// • Your life total becomes 4.
// • Discard your hand.
// • Each opponent creates five 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CAPTIVE_AUDIENCE, "Captive Audience", "{5}{B}{R}")
        // Rules 614.1c / 614.12 / 110.2: chosen as it enters, and it enters
        // under that opponent's control.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(Ability::Static(
            StaticAbility::EntersUnderChosenPlayersControl,
        ))
        .with_ability(
            // Rule 700.2a: never a mode chosen for it before.
            Ability::triggered_modal(
                Trigger::step_begins(Step::Upkeep, Who::You),
                None,
                vec![
                    (
                        vec![],
                        Effect::SetLifeTotal {
                            player: PlayerRef::Controller,
                            amount: Amount::Fixed(4),
                        },
                    ),
                    (
                        vec![],
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: None,
                        },
                    ),
                    (
                        vec![],
                        Effect::create_tokens_for(
                            PlayerRef::EachOpponent,
                            token("rna", token_ids::ZOMBIE_2_2_BLACK),
                            Amount::Fixed(5),
                        ),
                    ),
                ],
                true,
            )
            .with_text("At the beginning of your upkeep, choose one that hasn't been chosen —"),
        )
}
