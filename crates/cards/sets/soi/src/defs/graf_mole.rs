use crate::ids::GRAF_MOLE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Graf Mole: Whenever you sacrifice a Clue, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAF_MOLE, "Graf Mole", "{2}{G}", &["Mole", "Beast"], 2, 4)
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
                ),
                vec![],
                Effect::gain_life(3),
            )
            .with_text("Whenever you sacrifice a Clue, you gain 3 life."),
        )
}
