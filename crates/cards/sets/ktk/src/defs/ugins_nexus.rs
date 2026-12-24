use crate::ids::UGINS_NEXUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Ugin's Nexus: If a player would begin an extra turn, that player skips that turn instead.
// If Ugin's Nexus would be put into a graveyard from the battlefield, instead exile it and take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UGINS_NEXUS, "Ugin's Nexus", "{5}")
        .legendary()
        // Rules 500.7, 614.10.
        .with_ability(Ability::Static(StaticAbility::SkipExtraTurns))
        // Rule 614.1a: a replacement effect for its own zone change.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::attached_self(),
            },
            // "Instead exile it and take an extra turn": exiled as the
            // replacement (its own source; it has no linked ability that
            // reads the cards exiled with it), then the extra turn.
            instead: Instead::ExileWithSource(Some(Box::new(Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            }))),
        }))
}
