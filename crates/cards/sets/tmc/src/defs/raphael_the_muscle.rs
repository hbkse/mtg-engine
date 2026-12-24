use crate::helpers::*;
use crate::ids::RAPHAEL_THE_MUSCLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Raphael, the Muscle: Double all damage that creatures you control with counters on them would deal.
// When Raphael enters, create a Mutagen token.
// Partner—Character select (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPHAEL_THE_MUSCLE,
        "Raphael, the Muscle",
        "{4}{R}",
        &["Mutant", "Ninja", "Turtle"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: creatures_you_control().with_any_counter(),
            opponents_only: false,
            to_player: None,
            combat: None,
            to: None,
        },
        instead: Instead::Double,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tmc", token_ids::MUTAGEN), 1),
        )
        .with_text("When Raphael enters, create a Mutagen token."),
    )
}
