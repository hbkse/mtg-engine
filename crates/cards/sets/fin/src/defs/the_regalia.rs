use crate::ids::THE_REGALIA;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// The Regalia: Haste
// Whenever The Regalia attacks, reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield tapped and the rest on the bottom of your library in a random order.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_REGALIA, "The Regalia", "{4}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
            )
            .with_text("Whenever The Regalia attacks, reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield tapped and the rest on the bottom of your library in a random order."),
        )
        .with_ability(Ability::crew(1))
}
