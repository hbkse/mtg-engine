use crate::helpers::*;
use crate::ids::ANGELIC_FAVOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Angelic Favor: If you control a Plains, you may tap an untapped creature you control rather than pay this spell's mana cost.
// Cast this spell only during combat.
// Create a 4/4 white Angel creature token with flying. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANGELIC_FAVOR, "Angelic Favor", "{3}{W}")
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(you_control_one(ObjectFilter::permanent().subtype("Plains"))),
            additional: vec![Cost::tap_matching(
                ObjectFilter::creature().you_control().tapped(false),
                1,
            )],
            spend_only_mana_from: None,
        })
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: false,
        }))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("nem", token_ids::ANGEL_4_4_WHITE_FLYING), 1)
                    .named("created"),
                // Rule 603.7c: that token.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
}
