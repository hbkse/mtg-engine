use crate::helpers::*;
use crate::ids::SLAUGHTER_SPECIALIST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slaughter Specialist: When this creature enters, each opponent creates a 1/1 white Human creature token.
// Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLAUGHTER_SPECIALIST,
        "Slaughter Specialist",
        "{1}{B}",
        &["Vampire", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::EachOpponent,
            token("mid", token_ids::HUMAN_1_1_WHITE),
            Amount::Fixed(1),
        ))
        .with_text(
            "When this creature enters, each opponent creates a 1/1 white Human creature token.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.",
        ),
    )
}
