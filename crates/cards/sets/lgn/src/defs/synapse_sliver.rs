use crate::helpers::*;
use crate::ids::SYNAPSE_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Synapse Sliver: Whenever a Sliver deals combat damage to a player, its controller may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNAPSE_SLIVER,
        "Synapse Sliver",
        "{4}{U}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                of_type("Sliver"),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::performed_by(
                PlayerRef::ControllerOf(That::Triggering),
                may(Effect::DrawCards {
                    player: PlayerRef::ControllerOf(That::Triggering),
                    count: Amount::Fixed(1),
                }),
            ),
        )
        .with_text(
            "Whenever a Sliver deals combat damage to a player, its controller may draw a card.",
        ),
    )
}
