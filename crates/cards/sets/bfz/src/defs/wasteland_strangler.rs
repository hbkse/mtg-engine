use crate::helpers::*;
use crate::ids::WASTELAND_STRANGLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wasteland Strangler: Devoid (This card has no color.)
// When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WASTELAND_STRANGLER, "Wasteland Strangler", "{2}{B}", &["Eldrazi", "Processor"], 3, 2)
        .devoid()
        // Rules 118.12 / 118.3: "you may put ... If you do".
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::if_you_put_into_graveyard(opponent_card_in_exile(), 1, Effect::pump(0, -3, -3)),
            )
            .with_text("When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, target creature gets -3/-3 until end of turn."),
        )
}
