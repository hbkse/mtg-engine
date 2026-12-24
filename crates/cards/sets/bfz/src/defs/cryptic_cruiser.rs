use crate::helpers::*;
use crate::ids::CRYPTIC_CRUISER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cryptic Cruiser: Devoid (This card has no color.)
// {2}{U}, Put a card an opponent owns from exile into that player's graveyard: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPTIC_CRUISER, "Cryptic Cruiser", "{3}{U}", &["Eldrazi", "Processor"], 3, 3)
        .devoid()
        // Rules 118.3 / 602.2b.
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::put_into_graveyard(opponent_card_in_exile(), 1)],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{2}{U}, Put a card an opponent owns from exile into that player's graveyard: Tap target creature."),
        )
}
