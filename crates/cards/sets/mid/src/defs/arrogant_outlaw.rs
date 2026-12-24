use crate::helpers::*;
use crate::ids::ARROGANT_OUTLAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Arrogant Outlaw: When this creature enters, if an opponent lost life this turn, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARROGANT_OUTLAW, "Arrogant Outlaw", "{2}{B}", &["Vampire", "Noble"], 3, 2)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::opponent_lost_life_this_turn(),
                vec![],
                drain(2),
            )
            .with_text("When this creature enters, if an opponent lost life this turn, each opponent loses 2 life and you gain 2 life."),
        )
}
