use crate::helpers::*;
use crate::ids::THE_LAST_RONINS_TECHNIQUE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};

// The Last Ronin's Technique: Sneak {1}{W} (You may cast this spell for {1}{W} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Create three 1/1 white Ninja Turtle Spirit creature tokens. If this spell's sneak cost was paid, they enter tapped and attacking.
pub fn card() -> CardDefinition {
    let create = |tapped: bool| Effect::CreateTokens {
        player: PlayerRef::Controller,
        token: Box::new(token("tmt", token_ids::NINJA_TURTLE_SPIRIT)),
        count: 3.into(),
        tapped,
        counters: vec![],
        attached_to: None,
    };
    CardDefinition::instant(
        THE_LAST_RONINS_TECHNIQUE,
        "The Last Ronin's Technique",
        "{3}{W}",
    )
    .with_ability(Ability::sneak("{1}{W}"))
    .spell(
        vec![],
        Effect::if_else(
            Condition::AlternativeCostPaid(AlternativeCost::Sneak),
            // Rule 506.3a: put onto the battlefield attacking.
            Effect::seq(vec![
                create(true).named("created"),
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
            create(false),
        ),
    )
}
