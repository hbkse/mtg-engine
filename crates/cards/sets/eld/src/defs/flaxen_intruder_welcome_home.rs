use crate::helpers::*;
use crate::ids::FLAXEN_INTRUDER_WELCOME_HOME;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flaxen Intruder: Whenever this creature deals combat damage to a player, you may sacrifice it. When you do, destroy target artifact or enchantment.
// // Welcome Home: Create three 2/2 green Bear creature tokens. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAXEN_INTRUDER_WELCOME_HOME,
        "Flaxen Intruder",
        "{G}",
        &["Human", "Berserker"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                // Rule 603.12: a reflexive trigger, if you did.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(artifact_or_enchantment())],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice it. When you do, destroy target artifact or enchantment."),
    )
    .with_adventure(
        CardDefinition::sorcery(FLAXEN_INTRUDER_WELCOME_HOME, "Welcome Home", "{5}{G}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(token("eld", token_ids::BEAR_2_2_GREEN), 3),
            ),
    )
}
