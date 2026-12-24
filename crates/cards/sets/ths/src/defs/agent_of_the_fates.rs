use crate::ids::AGENT_OF_THE_FATES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Agent of the Fates: Deathtouch
// Heroic — Whenever you cast a spell that targets this creature, each opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_OF_THE_FATES,
        "Agent of the Fates",
        "{1}{B}{B}",
        &["Human", "Assassin"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, each opponent sacrifices a creature of their choice."),
    )
}
