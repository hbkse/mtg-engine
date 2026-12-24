use crate::helpers::*;
use crate::ids::TEAM_TRANSMITTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Team Transmitter: Whenever a Hero you control enters, you gain 1 life.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TEAM_TRANSMITTER, "Team Transmitter", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Hero").you_control()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a Hero you control enters, you gain 1 life."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
