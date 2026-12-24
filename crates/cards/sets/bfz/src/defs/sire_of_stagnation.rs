use crate::ids::SIRE_OF_STAGNATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Sire of Stagnation: Devoid (This card has no color.)
// Whenever a land an opponent controls enters, that player exiles the top two cards of their library and you draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIRE_OF_STAGNATION, "Sire of Stagnation", "{4}{U}{B}", &["Eldrazi"], 5, 7)
        .devoid()
        .with_ability(
            // "that player" is its controller.
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .opponent_controls(),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::ControllerOf(That::Triggering),
                        count: Box::new(Amount::Fixed(2)),
                    }),
                    Effect::draw(2),
                ]),
            )
            .with_text("Whenever a land an opponent controls enters, that player exiles the top two cards of their library and you draw two cards."),
        )
}
