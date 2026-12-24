use crate::helpers::*;
use crate::ids::PRODIGYS_PROTOTYPE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Prodigy's Prototype: Whenever one or more Vehicles you control attack, create a 1/1 colorless Pilot creature token with "This token crews Vehicles as though its power were 2 greater."
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PRODIGYS_PROTOTYPE, "Prodigy's Prototype", "{1}{W}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked)
                        .object(ObjectFilter::permanent().subtype("Vehicle").you_control()),
                ),
                vec![],
                Effect::create_tokens(
                    token(
                        "neo",
                        token_ids::PILOT_1_1_COLORLESS_THIS_CREATURE_CREWS_VEHICLES,
                    ),
                    1,
                ),
            )
            .with_text("Whenever one or more Vehicles you control attack, create a 1/1 colorless Pilot creature token with \"This token crews Vehicles as though its power were 2 greater.\""),
        )
        .with_ability(Ability::crew(2))
}
