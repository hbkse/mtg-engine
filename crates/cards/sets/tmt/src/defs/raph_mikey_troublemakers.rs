use crate::ids::RAPH_MIKEY_TROUBLEMAKERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Raph & Mikey, Troublemakers: Trample, haste
// Whenever Raph & Mikey attack, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield tapped and attacking and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPH_MIKEY_TROUBLEMAKERS,
        "Raph & Mikey, Troublemakers",
        "{5}{R/G}{R/G}",
        &["Mutant", "Ninja", "Turtle"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                }.named("revealed"),
                // Rule 508.4: it's attacking, but it never attacked.
                Effect::PutIntoCombatAttacking(Objects::named("revealed")),
            ]),
        )
        .with_text("Whenever Raph & Mikey attack, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield tapped and attacking and the rest on the bottom of your library in a random order."),
    )
}
