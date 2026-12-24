use crate::helpers::*;
use crate::ids::AMBITIOUS_AUGMENTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ambitious Augmenter: Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
// When this creature dies, if it had one or more counters on it, create a 0/0 green and blue Fractal creature token, then put this creature's counters on that token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMBITIOUS_AUGMENTER, "Ambitious Augmenter", "{G}", &["Turtle", "Wizard"], 1, 1)
        .with_ability(Ability::increment())
        .with_ability(
            Ability::triggered_if(
                Trigger::this_dies(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().with_any_counter(),
                },
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("sos", token_ids::FRACTAL), 1).named("created"),
                    Effect::PutItsCounters {
                        from: Objects::This,
                        on: Objects::named("created"),
                    },
                ]),
            )
            .with_text("When this creature dies, if it had one or more counters on it, create a 0/0 green and blue Fractal creature token, then put this creature's counters on that token."),
        )
}
