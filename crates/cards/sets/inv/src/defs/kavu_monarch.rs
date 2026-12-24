use crate::helpers::*;
use crate::ids::KAVU_MONARCH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Kavu Monarch: Kavu creatures have trample.
// Whenever another Kavu enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_MONARCH, "Kavu Monarch", "{2}{R}{R}", &["Kavu"], 3, 3)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Kavu"),
            Keyword::Trample,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Kavu").other()),
                vec![],
                plus_one(Objects::This, 1),
            )
            .with_text("Whenever another Kavu enters, put a +1/+1 counter on this creature."),
        )
}
