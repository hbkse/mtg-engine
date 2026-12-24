use crate::helpers::*;
use crate::ids::HAAZDA_MARSHAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Haazda Marshal: Whenever this creature and at least two other creatures attack, create a 1/1 white Soldier creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAAZDA_MARSHAL,
        "Haazda Marshal",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: control_at_least(ObjectFilter::creature().attacking().other(), 2),
            },
            vec![],
            Effect::create_tokens(token("grn", token_ids::SOLDIER_1_1_WHITE_LIFELINK), 1),
        )
        .with_text("Whenever this creature and at least two other creatures attack, create a 1/1 white Soldier creature token with lifelink."),
    )
}
