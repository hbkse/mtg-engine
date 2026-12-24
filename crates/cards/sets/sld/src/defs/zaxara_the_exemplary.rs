use crate::helpers::*;
use crate::ids::ZAXARA_THE_EXEMPLARY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Zaxara, the Exemplary: Deathtouch
// {T}: Add two mana of any one color.
// Whenever you cast a spell with {X} in its mana cost, create a 0/0 green Hydra creature token, then put X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAXARA_THE_EXEMPLARY,
        "Zaxara, the Exemplary",
        "{1}{B}{G}{U}",
        &["Nightmare", "Hydra"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 2,
        }),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().x_in_mana_cost()),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("c20", token_ids::HYDRA_0_0_GREEN), 1).named("hydra"),
                Effect::PutCounters {
                    on: Objects::named("hydra"),
                    counter: CounterKind::PlusOnePlusOne,
                    // The X of the spell cast (ruling), once for {X}{X} too.
                    count: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ValueOfX,
                    },
                },
            ]),
        )
        .with_text("Whenever you cast a spell with {X} in its mana cost, create a 0/0 green Hydra creature token, then put X +1/+1 counters on it."),
    )
}
