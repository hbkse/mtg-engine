use crate::helpers::*;
use crate::ids::CRUEL_CELEBRANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cruel Celebrant: Whenever this creature or another creature or planeswalker you control dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRUEL_CELEBRANT, "Cruel Celebrant", "{W}{B}", &["Vampire"], 1, 2)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creature_or_planeswalker().you_control().other(),
                ])),
                vec![],
                drain(1),
            )
            .with_text("Whenever this creature or another creature or planeswalker you control dies, each opponent loses 1 life and you gain 1 life."),
        )
}
