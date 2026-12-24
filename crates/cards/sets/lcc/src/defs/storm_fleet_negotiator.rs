use crate::helpers::*;
use crate::ids::STORM_FLEET_NEGOTIATOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Storm Fleet Negotiator: Flying
// Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you create a Map token. Then each player draws a card. (A Map token is an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_FLEET_NEGOTIATOR,
        "Storm Fleet Negotiator",
        "{2}{U}",
        &["Siren", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::EachPlayer,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("revealed"),
            create_maps(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .not_type(CardType::Land)
                        .among(Objects::named("revealed")),
                ),
                what: Aggregate::Count,
            }),
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            },
        ]))
        .with_text("Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you create a Map token. Then each player draws a card."),
    )
}
