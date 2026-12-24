use crate::helpers::*;
use crate::ids::DARKBLADE_AGENT;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Darkblade Agent: As long as you've surveilled this turn, this creature has deathtouch and "Whenever this creature deals combat damage to a player, you draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKBLADE_AGENT,
        "Darkblade Agent",
        "{1}{U}{B}",
        &["Human", "Assassin"],
        2,
        3,
    )
    .with_ability(self_static(
        Condition::you_surveilled_this_turn(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Deathtouch)),
        },
    ))
    .with_ability(self_static(
        Condition::you_surveilled_this_turn(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::draw(1),
            )),
        },
    ))
}
