use crate::ids::HAMMERS_OF_MORADIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hammers of Moradin: Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Whenever this creature attacks, for each opponent, tap up to one target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAMMERS_OF_MORADIN, "Hammers of Moradin", "{2}{W}", &["Dwarf", "Cleric"], 3, 3)
        .with_ability(Ability::myriad())
        .with_ability(
            // Two players: up to one creature of the one opponent.
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature().opponent_controls().optional()],
                Effect::Tap(Objects::EachTarget),
            )
            .with_text("Whenever this creature attacks, for each opponent, tap up to one target creature that player controls."),
        )
}
