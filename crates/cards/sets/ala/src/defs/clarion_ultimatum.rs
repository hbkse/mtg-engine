use crate::ids::CLARION_ULTIMATUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, Together};

// Clarion Ultimatum: Choose five permanents you control. For each of those permanents, you may search your library for a card with the same name as that permanent. Put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let chosen = ObjectFilter::permanent().among(Objects::named("chosen"));
    CardDefinition::sorcery(
        CLARION_ULTIMATUM,
        "Clarion Ultimatum",
        "{G}{G}{W}{W}{W}{U}{U}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent().you_control(),
                5,
            )
            .named("chosen"),
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().shares(SharedQuality::Name, chosen.clone()),
                max: Amount::Fixed(5),
                together: vec![Together::EachSharesANameWithADifferent(Box::new(chosen))],
                destination: CardDestination::BattlefieldTapped,
            },
        ]),
    )
}
