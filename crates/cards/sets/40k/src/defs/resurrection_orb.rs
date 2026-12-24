use crate::helpers::*;
use crate::ids::RESURRECTION_ORB;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Resurrection Orb: Equipped creature has lifelink.
// Whenever equipped creature dies, return that card to the battlefield under its owner's control at the beginning of the next end step.
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RESURRECTION_ORB, "Resurrection Orb", "{2}", "{4}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![], // Rules 603.7c / 400.7: that card, if it's still in the graveyard.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }),
            )
            .with_text("Whenever equipped creature dies, return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
