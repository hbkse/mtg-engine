use crate::ids::BLIND_ZEALOT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blind Zealot: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, destroy target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIND_ZEALOT,
        "Blind Zealot",
        "{1}{B}{B}",
        &["Phyrexian", "Human", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(
        // The target is chosen as the trigger goes on the stack.
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::creature().triggering_player_controls(),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::Destroy(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, destroy target creature that player controls."),
    )
}
