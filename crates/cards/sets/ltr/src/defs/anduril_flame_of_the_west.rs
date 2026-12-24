use crate::helpers::*;
use crate::ids::ANDURIL_FLAME_OF_THE_WEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Andúril, Flame of the West: Equipped creature gets +3/+1.
// Whenever equipped creature attacks, create two tapped 1/1 white Spirit creature tokens with flying. If that creature is legendary, instead create two of those tokens that are tapped and attacking.
// Equip {2}
pub fn card() -> CardDefinition {
    let spirits = || {
        Effect::create_tokens(token("ltr", token_ids::SPIRIT_1_1_WHITE_FLYING), 2)
            .tokens_tapped()
            .named("created")
    };
    CardDefinition::equipment(ANDURIL_FLAME_OF_THE_WEST, "Andúril, Flame of the West", "{3}", "{2}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent().supertype(Supertype::Legendary),
                    },
                    Effect::seq(vec![
                        spirits(),
                        Effect::PutIntoCombatAttacking(Objects::named("created")),
                    ]),
                    spirits(),
                ),
            )
            .with_text("Whenever equipped creature attacks, create two tapped 1/1 white Spirit creature tokens with flying. If that creature is legendary, instead create two of those tokens that are tapped and attacking."),
        )
}
