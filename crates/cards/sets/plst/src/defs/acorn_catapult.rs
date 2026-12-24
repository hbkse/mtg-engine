use crate::helpers::*;
use crate::ids::ACORN_CATAPULT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Acorn Catapult: {1}, {T}: This artifact deals 1 damage to any target. That permanent's controller or that player creates a 1/1 green Squirrel creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ACORN_CATAPULT, "Acorn Catapult", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::create_tokens_for(
                    PlayerRef::TargetOrItsController(0),
                    token("pcy", token_ids::SQUIRREL),
                    Amount::Fixed(1),
                ),
            ]),
        )
        .with_text("{1}, {T}: This artifact deals 1 damage to any target. That permanent's controller or that player creates a 1/1 green Squirrel creature token."),
    )
}
