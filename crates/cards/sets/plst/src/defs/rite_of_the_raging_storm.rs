use crate::helpers::*;
use crate::ids::RITE_OF_THE_RAGING_STORM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Rite of the Raging Storm: Creatures named Lightning Rager can't attack you or planeswalkers you control.
// At the beginning of each player's upkeep, that player creates a 5/1 red Elemental creature token named Lightning Rager. It has trample, haste, and "At the beginning of the end step, sacrifice this token."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RITE_OF_THE_RAGING_STORM, "Rite of the Raging Storm", "{3}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().named("Lightning Rager"),
            restriction: Restriction::cant_attack_player_or_planeswalkers(Who::You),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Triggering,
                    token("c15", token_ids::LIGHTNING_RAGER),
                    Amount::Fixed(1),
                ),
            )
            .with_text("At the beginning of each player's upkeep, that player creates a 5/1 red Elemental creature token named Lightning Rager. It has trample, haste, and \"At the beginning of the end step, sacrifice this token.\""),
        )
}
