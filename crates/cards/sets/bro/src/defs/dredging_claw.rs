use crate::ids::DREDGING_CLAW;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dredging Claw: Equipped creature gets +1/+0 and has menace. (It can't be blocked except by two or more creatures.)
// Whenever a creature enters from your graveyard, you may attach this Equipment to it.
// Equip {1}{B} ({1}{B}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DREDGING_CLAW, "Dredging Claw", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::enters(ObjectFilter::creature().you_own())
                        .with(EventPredicate::From(FilterZone::Graveyard)),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::This,
                        to: Objects::Triggering,
                    }),
                },
            )
            .with_text("Whenever a creature enters from your graveyard, you may attach this Equipment to it."),
        )
        .with_ability(Ability::equip("{1}{B}"))
}
