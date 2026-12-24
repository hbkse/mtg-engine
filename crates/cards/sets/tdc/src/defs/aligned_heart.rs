use crate::helpers::*;
use crate::ids::ALIGNED_HEART;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Aligned Heart: Flurry — Whenever you cast your second spell each turn, put a rally counter on this enchantment. Then create a 1/1 white Monk creature token with prowess for each rally counter on it. (Whenever you cast a noncreature spell, the token gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALIGNED_HEART, "Aligned Heart", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("rally"), 1),
                // Rule 608.2h: its counters as it last existed if it's gone.
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("tdm", token_ids::MONK_1_1_WHITE),
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("rally")),
                    },
                ),
            ]),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, put a rally counter on this enchantment. Then create a 1/1 white Monk creature token with prowess for each rally counter on it."),
    )
}
