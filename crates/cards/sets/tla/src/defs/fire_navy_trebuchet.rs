use crate::helpers::*;
use crate::ids::FIRE_NAVY_TREBUCHET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;

// Fire Navy Trebuchet: Defender, reach
// Whenever you attack, create a 2/1 colorless Construct artifact creature token with flying named Ballistic Boulder that's tapped and attacking. Sacrifice that token at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NAVY_TREBUCHET,
        "Fire Navy Trebuchet",
        "{2}{B}",
        &["Wall"],
        0,
        4,
    )
    .also_type(Artifact)
    .with_keywords(&[Defender, Reach])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("tla", token_ids::BALLISTIC_BOULDER)),
                    count: 1.into(),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                }.named("created"),
                // Rule 508.4: it enters attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                // Rule 603.7c: "that token".
                Effect::Delayed {
                    at: DelayedAt::NextEndStep,
                    effect: Box::new(Effect::sacrifice(Objects::named("created"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("Whenever you attack, create a 2/1 colorless Construct artifact creature token with flying named Ballistic Boulder that's tapped and attacking. Sacrifice that token at the beginning of the next end step."),
    )
}
