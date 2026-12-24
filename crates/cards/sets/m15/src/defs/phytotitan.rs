use crate::ids::PHYTOTITAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// Phytotitan: When this creature dies, return it to the battlefield tapped under its owner's control at the beginning of their next upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYTOTITAN,
        "Phytotitan",
        "{4}{G}{G}",
        &["Plant", "Elemental"],
        7,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Rule 603.7: a delayed trigger at its owner's next upkeep; "it"
            // is the card it became in the graveyard (400.7), found only if
            // it's still there.
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::step_begins_of(
                    Step::Upkeep,
                    PlayerRef::OwnerOfThis,
                ))),
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ),
        )
        .with_text("When this creature dies, return it to the battlefield tapped under its owner's control at the beginning of their next upkeep."),
    )
}
