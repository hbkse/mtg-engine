use crate::helpers::*;
use crate::ids::JACKDAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Jackdaw: Whenever Jackdaw deals combat damage to a player, you may discard your hand. If you do, draw a card for each artifact you control.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JACKDAW, "Jackdaw", "{1}{U}{R}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                // It may be chosen with no card in hand.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: None,
                        },
                        Effect::DrawCards {
                            player: PlayerRef::Controller,
                            count: artifacts_you_control(),
                        },
                    ])),
                },
            )
            .with_text("Whenever Jackdaw deals combat damage to a player, you may discard your hand. If you do, draw a card for each artifact you control."),
        )
        .with_ability(Ability::crew(3))
}
