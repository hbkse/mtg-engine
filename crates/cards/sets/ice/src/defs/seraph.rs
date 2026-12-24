use crate::ids::SERAPH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Seraph: Flying
// Whenever a creature dealt damage by this creature this turn dies, put that card onto the battlefield under your control at the beginning of the next end step. Sacrifice the creature when you lose control of this creature.
pub fn card() -> CardDefinition {
    // At the end step the creature it becomes follows them (by name,
    // index 2 of the next delayed trigger, whose source is still this
    // creature, rule 603.7e).
    CardDefinition::creature(SERAPH, "Seraph", "{6}{W}", &["Angel"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().damaged_by_source()),
                vec![],
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::Triggering,
                            owner_controls: false,
                            under: Some(PlayerRef::Controller),
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }.named("entered"),
                        Effect::delayed(
                            DelayedAt::LoseControlOfSource,
                            Effect::sacrifice(Objects::named("entered")),
                        ),
                    ]),
                ),
            )
            .with_text("Whenever a creature dealt damage by this creature this turn dies, put that card onto the battlefield under your control at the beginning of the next end step. Sacrifice the creature when you lose control of this creature."),
        )
}
