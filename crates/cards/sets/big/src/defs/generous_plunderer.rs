use crate::helpers::*;
use crate::ids::GENEROUS_PLUNDERER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Generous Plunderer: Menace
// At the beginning of your upkeep, you may create a Treasure token. When you do, target opponent creates a tapped Treasure token.
// Whenever this creature attacks, it deals damage to defending player equal to the number of artifacts they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENEROUS_PLUNDERER,
        "Generous Plunderer",
        "{1}{R}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::create_tokens(token("big", token_ids::TREASURE), 1),
                    // Rule 603.12: a reflexive trigger, with its own target.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::opponent()],
                        effect: Box::new(Effect::CreateTokens {
                            player: PlayerRef::Target(0),
                            token: Box::new(token("big", token_ids::TREASURE)),
                            count: 1.into(),
                            tapped: true,
                            counters: vec![],
                            attached_to: None,
                        }),
                    },
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may create a Treasure token. When you do, target opponent creates a tapped Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::DefendingPlayer),
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .controlled_by(ControllerFilter::DefendingPlayer),
                ),
            },
        )
        .with_text("Whenever this creature attacks, it deals damage to defending player equal to the number of artifacts they control."),
    )
}
