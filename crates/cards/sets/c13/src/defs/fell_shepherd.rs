use crate::helpers::*;
use crate::ids::FELL_SHEPHERD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fell Shepherd: Whenever this creature deals combat damage to a player, you may return to your hand all creature cards that were put into your graveyard from the battlefield this turn.
// {B}, Sacrifice another creature: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FELL_SHEPHERD, "Fell Shepherd", "{5}{B}{B}", &["Avatar"], 8, 6)
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Matching(
                        creature_card_in_your_graveyard()
                            .put_into_graveyard_from_battlefield_this_turn(),
                    ))),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may return to your hand all creature cards that were put into your graveyard from the battlefield this turn."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{B}"),
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![TargetSpec::creature()],
                Effect::pump(0, -2, -2),
            )
            .with_text("{B}, Sacrifice another creature: Target creature gets -2/-2 until end of turn."),
        )
}
