use crate::ids::LIVING_DEATH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Living Death: Each player exiles all creature cards from their graveyard, then sacrifices all creatures they control, then puts all cards they exiled this way onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIVING_DEATH, "Living Death", "{3}{B}{B}")
        // The exiled cards, kept past the sacrifice (608.2c).
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                ))
                .named("exiled"),
                Effect::sacrifice_by(
                    Objects::Matching(ObjectFilter::creature()),
                    PlayerRef::EachPlayer,
                ),
                Effect::performed_by(
                    PlayerRef::EachPlayer,
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
            ]),
        )
}
