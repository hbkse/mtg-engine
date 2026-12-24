use crate::helpers::*;
use crate::ids::VITO_FANATIC_OF_ACLAZOTZ;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Vito, Fanatic of Aclazotz: Flying
// Whenever you sacrifice another permanent, you gain 2 life if this is the first time this ability has resolved this turn. If it's the second time, each opponent loses 2 life. If it's the third time, create a 4/3 white and black Vampire Demon creature token with flying.
pub fn card() -> CardDefinition {
    let time = |n: i32| Condition::AmountEquals {
        amount: Amount::ThisAbilityResolutionsThisTurn,
        n,
    };
    CardDefinition::creature(
        VITO_FANATIC_OF_ACLAZOTZ,
        "Vito, Fanatic of Aclazotz",
        "{2}{W}{B}",
        &["Vampire", "Demon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .object(ObjectFilter::permanent().other())
                    .by(Who::You),
            ),
            vec![],
            Effect::seq(vec![
                Effect::when(time(1), Effect::gain_life(2)),
                Effect::when(time(2), lose(2, PlayerRef::EachOpponent)),
                Effect::when(
                    time(3),
                    Effect::create_tokens(token("lci", token_ids::VAMPIRE_DEMON), 1),
                ),
            ]),
        )
        .with_text("Whenever you sacrifice another permanent, you gain 2 life if this is the first time this ability has resolved this turn. If it's the second time, each opponent loses 2 life. If it's the third time, create a 4/3 white and black Vampire Demon creature token with flying."),
    )
}
