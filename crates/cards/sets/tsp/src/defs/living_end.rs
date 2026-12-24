use crate::ids::LIVING_END;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Living End: Suspend 3—{2}{B}{B}
// Each player exiles all creature cards from their graveyard, then sacrifices all creatures they control, then puts all cards they exiled this way onto the battlefield.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): only ever cast through suspend; its
    // color comes from its color indicator (204).
    CardDefinition::sorcery(LIVING_END, "Living End", "")
        .with_color_indicator(&[Color::Black])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    ),
                    until_source_leaves: false,
                }
                .named("exiled"),
                // The exiled cards, kept past the sacrifice (608.2c).
                Effect::sacrifice_by(
                    Objects::Matching(ObjectFilter::creature()),
                    PlayerRef::EachPlayer,
                ),
                // Rule 608.2c: each player puts their own.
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
        .suspend(3, "{2}{B}{B}")
}
