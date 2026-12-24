use crate::helpers::*;
use crate::ids::COURIER_BAT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Courier Bat: Flying
// When this creature enters, if you gained life this turn, return up to one target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COURIER_BAT, "Courier Bat", "{2}{B}", &["Bat"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                gained_life_this_turn(),
                vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature enters, if you gained life this turn, return up to one target creature card from your graveyard to your hand."),
        )
}
