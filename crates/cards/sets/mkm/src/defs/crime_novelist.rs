use crate::helpers::*;
use crate::ids::CRIME_NOVELIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Crime Novelist: Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIME_NOVELIST,
        "Crime Novelist",
        "{2}{R}",
        &["Goblin", "Bard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(Artifact)),
            ),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::add_mana(ManaType::Red),
            ]),
        )
        .with_text(
            "Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and add {R}.",
        ),
    )
}
