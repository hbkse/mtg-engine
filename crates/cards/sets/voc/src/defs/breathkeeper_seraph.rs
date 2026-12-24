use crate::helpers::*;
use crate::ids::BREATHKEEPER_SERAPH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Breathkeeper Seraph: Flying, soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as Breathkeeper Seraph is paired with another creature, each of those creatures has "When this creature dies, you may return it to the battlefield under its owner's control at the beginning of your next upkeep."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREATHKEEPER_SERAPH,
        "Breathkeeper Seraph",
        "{4}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        Ability::when_dies(Effect::delayed(
            DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
            // Rule 603.5: "you may" is decided as it would be returned.
            Effect::Optional {
                effect: Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            },
        ))
        .with_text("When this creature dies, you may return it to the battlefield under its owner's control at the beginning of your next upkeep."),
    ))
}
