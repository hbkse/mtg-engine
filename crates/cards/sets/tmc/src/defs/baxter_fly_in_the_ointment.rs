use crate::helpers::*;
use crate::ids::BAXTER_FLY_IN_THE_OINTMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Baxter, Fly in the Ointment: Whenever Baxter enters or attacks, each creature you control with a counter on it gains flying until end of turn.
// Whenever you draw a card, put a +1/+1 counter on Baxter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BAXTER_FLY_IN_THE_OINTMENT, "Baxter, Fly in the Ointment", "{3}{U}", &["Insect", "Mutant", "Scientist"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().with_any_counter()),
                    Keyword::Flying,
                ),
            )
            .with_text("Whenever Baxter enters or attacks, each creature you control with a counter on it gains flying until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, None),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever you draw a card, put a +1/+1 counter on Baxter."),
        )
}
