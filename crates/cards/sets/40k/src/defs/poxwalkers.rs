use crate::ids::POXWALKERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Poxwalkers: Deathtouch
// Curse of the Walking Pox — Whenever you cast a spell from anywhere other than your hand, return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POXWALKERS, "Poxwalkers", "{2}{B}", &["Zombie"], 3, 1)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
                None,
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .with_text("Curse of the Walking Pox — Whenever you cast a spell from anywhere other than your hand, return this card from your graveyard to the battlefield tapped."),
        )
}
