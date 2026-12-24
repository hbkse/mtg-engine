use crate::helpers::*;
use crate::ids::KIORA_OF_SALT_AND_SAND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kiora of Salt and Sand: Whenever you attack, if you've activated a loyalty ability this turn, untap target attacking creature. It can't be blocked this turn. Planeswalkers you control have "[−8]: Create an 8/8 blue Leviathan creature token with hexproof."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIORA_OF_SALT_AND_SAND,
        "Kiora of Salt and Sand",
        "{1}{G}{U}",
        &["Merfolk", "Noble"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::attack(Who::You, 1),
            Condition::you_activated_loyalty_ability_this_turn(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever you attack, if you've activated a loyalty ability this turn, untap target attacking creature. It can't be blocked this turn."),
    )
    .with_ability(planeswalkers_have(
        Ability::loyalty(
            -8,
            vec![],
            Effect::create_tokens(token("fra", token_ids::LEVIATHAN_8_8_BLUE), 1),
        )
        .with_text("−8: Create an 8/8 blue Leviathan creature token with hexproof."),
    ))
}
