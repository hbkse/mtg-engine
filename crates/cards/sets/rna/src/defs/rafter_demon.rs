use crate::helpers::*;
use crate::ids::RAFTER_DEMON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Rafter Demon: Spectacle {3}{B}{R} (You may cast this spell for its spectacle cost rather than its mana cost if an opponent lost life this turn.)
// When this creature enters, if its spectacle cost was paid, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAFTER_DEMON, "Rafter Demon", "{2}{B}{R}", &["Demon"], 4, 2)
        .with_ability(Ability::spectacle("{3}{B}{R}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::spectacle_cost_paid(),
                vec![],
                discard_for(1, PlayerRef::EachOpponent),
            )
            .with_text("When this creature enters, if its spectacle cost was paid, each opponent discards a card."),
        )
}
