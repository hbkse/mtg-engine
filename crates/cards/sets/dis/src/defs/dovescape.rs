use crate::helpers::*;
use crate::ids::DOVESCAPE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Dovescape: ({W/U} can be paid with either {W} or {U}.)
// Whenever a player casts a noncreature spell, counter that spell. That player creates X 1/1 white and blue Bird creature tokens with flying, where X is the spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DOVESCAPE, "Dovescape", "{3}{W/U}{W/U}{W/U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().not_type(CardType::Creature)),
            vec![],
            Effect::seq(vec![
                Effect::counter(Objects::Triggering),
                // The tokens are made even if the spell can't be countered.
                Effect::create_tokens_for(
                    PlayerRef::Triggering,
                    token("gk2", token_ids::BIRD_1_1_WHITE_BLUE),
                    Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    },
                ),
            ]),
        )
        .with_text("Whenever a player casts a noncreature spell, counter that spell. That player creates X 1/1 white and blue Bird creature tokens with flying, where X is the spell's mana value."),
    )
}
