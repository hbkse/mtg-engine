use crate::helpers::*;
use crate::ids::KAVARON_HARRIER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::DelayedAt;

// Kavaron Harrier: Whenever this creature attacks, you may pay {2}. If you do, create a 2/2 colorless Robot artifact creature token that's tapped and attacking. Sacrifice that token at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAVARON_HARRIER,
        "Kavaron Harrier",
        "{R}",
        &["Robot", "Soldier"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{2}"),
                life: 0,
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("eoe", token_ids::ROBOT_2_2_COLORLESS)),
                    count: 1.into(),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                }.named("created"),
                // Rule 508.4: it enters attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                Effect::delayed(DelayedAt::EndOfCombat, Effect::sacrifice(Objects::named("created"))),
            ]))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may pay {2}. If you do, create a 2/2 colorless Robot artifact creature token that's tapped and attacking. Sacrifice that token at end of combat."),
    )
}
