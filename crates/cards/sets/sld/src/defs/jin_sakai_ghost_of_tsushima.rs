use crate::helpers::*;
use crate::ids::JIN_SAKAI_GHOST_OF_TSUSHIMA;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jin Sakai, Ghost of Tsushima: Whenever Jin Sakai deals combat damage to a player, draw a card.
// Whenever a creature you control attacks a player, if no other creatures are attacking that player, choose one —
// • Standoff — It gains double strike until end of turn.
// • Ghost — It can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JIN_SAKAI_GHOST_OF_TSUSHIMA, "Jin Sakai, Ghost of Tsushima", "{1}{W}{U}{B}", &["Human", "Samurai"], 2, 4)
        .legendary()
        .with_ability(
            Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::draw(1))
                .with_text("Whenever Jin Sakai deals combat damage to a player, draw a card."),
        )
        .with_ability(
            Ability::triggered_modal(
                Trigger::AttacksPlayerAlone(creatures_you_control()),
                // Rule 603.4: checked again as it resolves.
                Some(Condition::AmountEquals {
                    amount: count(
                        ObjectFilter::creature()
                            .attacking_player(ControllerFilter::TriggeringPlayer)
                            .other_than(Objects::Triggering),
                    ),
                    n: 0,
                }),
                vec![
                    // "Standoff".
                    (vec![], Effect::gain_keyword(Objects::Triggering, Keyword::DoubleStrike)),
                    // "Ghost".
                    (vec![], Effect::restrict(Objects::Triggering, Restriction::CantBeBlocked)),
                ],
                false,
            )
            .with_text("Whenever a creature you control attacks a player, if no other creatures are attacking that player, choose one —\n• Standoff — It gains double strike until end of turn.\n• Ghost — It can't be blocked this turn."),
        )
}
