use crate::helpers::*;
use crate::ids::CULMINATION_OF_STUDIES;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Culmination of Studies: Exile the top X cards of your library. For each land card exiled this way, create a Treasure token. For each blue card exiled this way, draw a card. For each red card exiled this way, Culmination of Studies deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    // Rule 608.2c: "exiled this way", counted from the zone changes of
    // this resolution (later effects move other objects).
    let exiled = |filter: ObjectFilter| Amount::CountEvents {
        event: EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Library)
            .to(FilterZone::Exile)
            .object(filter),
        window: Window::ThisResolution,
    };
    let any_zone = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(
        CULMINATION_OF_STUDIES,
        "Culmination of Studies",
        "{X}{U}{R}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::X),
            }),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("stx", token_ids::TREASURE),
                exiled(any_zone().with_type(CardType::Land)),
            ),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: exiled(any_zone().color(Color::Blue)),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: exiled(any_zone().color(Color::Red)),
            },
        ]),
    )
}
