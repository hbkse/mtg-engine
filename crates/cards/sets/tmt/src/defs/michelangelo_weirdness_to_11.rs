use crate::helpers::*;
use crate::ids::MICHELANGELO_WEIRDNESS_TO_11;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Michelangelo, Weirdness to 11: When Michelangelo enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MICHELANGELO_WEIRDNESS_TO_11,
        "Michelangelo, Weirdness to 11",
        "{1}{G}",
        &["Mutant", "Ninja", "Turtle"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
        )
        .with_text("When Michelangelo enters, create a Mutagen token."),
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            creatures_you_control(),
            Some(CounterKind::PlusOnePlusOne),
            Who::Any,
        ),
        instead: Instead::plus(1),
    }))
}
