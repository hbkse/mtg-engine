use crate::helpers::*;
use crate::ids::ANNIE_JOINS_UP;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Annie Joins Up: When Annie Joins Up enters, it deals 5 damage to target creature or planeswalker an opponent controls.
// If a triggered ability of a legendary creature you control triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANNIE_JOINS_UP, "Annie Joins Up", "{1}{R}{G}{W}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creature_or_planeswalker().opponent_controls())],
                Effect::damage(5, 0),
            )
            .with_text("When Annie Joins Up enters, it deals 5 damage to target creature or planeswalker an opponent controls."),
        )
        // Rule 603.2d.
        .with_ability(Ability::Static(StaticAbility::triggers_additional_time(
            creatures_you_control().supertype(Supertype::Legendary),
        )))
}
