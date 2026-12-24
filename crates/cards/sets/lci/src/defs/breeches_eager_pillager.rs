use crate::helpers::*;
use crate::ids::BREECHES_EAGER_PILLAGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Breeches, Eager Pillager: First strike
// Whenever a Pirate you control attacks, choose one that hasn't been chosen this turn —
// • Create a Treasure token.
// • Target creature can't block this turn.
// • Exile the top card of your library. You may play it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREECHES_EAGER_PILLAGER,
        "Breeches, Eager Pillager",
        "{2}{R}",
        &["Goblin", "Pirate"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered_modal(
            Trigger::attacks(ObjectFilter::permanent().subtype("Pirate").you_control()),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("lci", token_ids::TREASURE), 1),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                ),
                (vec![], may_play_top(1, None, PlayUntil::EndOfTurn)),
            ],
            false,
        )
        .modes_once_each_turn()
        .with_text(
            "Whenever a Pirate you control attacks, choose one that hasn't been chosen this turn —",
        ),
    )
}
