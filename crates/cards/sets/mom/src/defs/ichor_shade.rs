use crate::helpers::*;
use crate::ids::ICHOR_SHADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::FilterZone;

// Ichor Shade: At the beginning of your end step, if an artifact or creature was put into a graveyard from the battlefield this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICHOR_SHADE,
        "Ichor Shade",
        "{2}{B}",
        &["Phyrexian", "Shade"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Graveyard)
                    .object(artifact_or_creature()),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("At the beginning of your end step, if an artifact or creature was put into a graveyard from the battlefield this turn, put a +1/+1 counter on this creature."),
    )
}
