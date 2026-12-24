use crate::helpers::*;
use crate::ids::SOUL_SWALLOWER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Soul Swallower: Trample
// Delirium — At the beginning of your upkeep, if there are four or more card types among cards in your graveyard, put three +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOUL_SWALLOWER, "Soul Swallower", "{2}{G}{G}", &["Wurm"], 3, 3)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                delirium(),
                vec![],
                plus_one(Objects::This, 3),
            )
            .with_text("Delirium — At the beginning of your upkeep, if there are four or more card types among cards in your graveyard, put three +1/+1 counters on this creature."),
        )
}
