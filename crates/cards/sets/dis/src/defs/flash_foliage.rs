use crate::helpers::*;
use crate::ids::FLASH_FOLIAGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Flash Foliage: Cast this spell only during combat after blockers are declared.
// Create a 1/1 green Saproling creature token that's blocking target creature attacking you.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLASH_FOLIAGE, "Flash Foliage", "{2}{G}")
        .with_ability(Ability::CastOnly(Condition::DuringCombatAfterBlockers))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking_player(ControllerFilter::You),
            )],
            Effect::seq(vec![
                Effect::create_tokens(token("dis", token_ids::SAPROLING), 1).named("created"),
                // Rule 509.4: it never "blocked".
                Effect::PutIntoCombatBlocking {
                    what: Objects::named("created"),
                    attacker: Objects::Target(0),
                },
                Effect::draw(1),
            ]),
        )
}
