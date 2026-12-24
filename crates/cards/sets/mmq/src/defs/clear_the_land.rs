use crate::helpers::*;
use crate::ids::CLEAR_THE_LAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Clear the Land: Each player reveals the top five cards of their library, puts all land cards revealed this way onto the battlefield tapped, and exiles the rest.
pub fn card() -> CardDefinition {
    let revealed = || {
        ObjectFilter::in_zone(FilterZone::Library)
            .for_any_player()
            .among(Objects::named("remembered"))
    };
    CardDefinition::sorcery(CLEAR_THE_LAND, "Clear the Land", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call(
                "remembered",
                Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(5)),
                },
            ),
            Effect::Reveal(Objects::named("remembered")),
            // Each player puts their own (608.2c), all at once.
            Effect::performed_by(
                PlayerRef::EachPlayer,
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(revealed().with_type(CardType::Land)),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            ),
            // "The rest": the nonland cards, not a land that couldn't enter.
            Effect::exile(Objects::Matching(revealed().not_type(CardType::Land))),
        ]),
    )
}
