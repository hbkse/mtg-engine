use crate::helpers::*;
use crate::ids::BROOD_SLIVER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Brood Sliver: Whenever a Sliver deals combat damage to a player, its controller may create a 1/1 colorless Sliver creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROOD_SLIVER, "Brood Sliver", "{4}{G}", &["Sliver"], 3, 3)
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
                    may(Effect::create_tokens_for(
 PlayerRef::ControllerOf(That::Triggering),
 token("lgn", token_ids::SLIVER),
 Amount::Fixed(1),
 )),
                ),
            )
            .with_text("Whenever a Sliver deals combat damage to a player, its controller may create a 1/1 colorless Sliver creature token."),
        )
}
