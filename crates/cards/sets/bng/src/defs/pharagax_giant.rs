use crate::helpers::*;
use crate::ids::PHARAGAX_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Pharagax Giant: Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, this creature deals 5 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHARAGAX_GIANT, "Pharagax Giant", "{4}{R}", &["Giant"], 3, 3)
        .with_ability(Ability::tribute(2))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::tribute_not_paid(),
                vec![],
                damage_each_opponent(5),
            )
            .with_text("When this creature enters, if tribute wasn't paid, this creature deals 5 damage to each opponent."),
        )
}
