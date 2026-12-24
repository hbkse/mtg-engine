use crate::ids::JET_REBEL_LEADER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Jet, Rebel Leader: Whenever Jet attacks, look at the top five cards of your library. You may put a creature card with mana value 3 or less from among them onto the battlefield tapped and attacking. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JET_REBEL_LEADER,
        "Jet, Rebel Leader",
        "{3}{W}",
        &["Human", "Rebel", "Ally"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .max_mana_value(3),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }
                .named("entered"),
                // Rule 508.4: it's attacking, but it never attacked.
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
            ]),
        )
        .with_text("Whenever Jet attacks, look at the top five cards of your library. You may put a creature card with mana value 3 or less from among them onto the battlefield tapped and attacking. Put the rest on the bottom of your library in a random order."),
    )
}
