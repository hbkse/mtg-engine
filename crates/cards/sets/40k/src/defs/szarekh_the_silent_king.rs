use crate::ids::SZAREKH_THE_SILENT_KING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Szarekh, the Silent King: Flying
// My Will Be Done — Whenever Szarekh attacks, mill three cards. You may put an artifact creature card or Vehicle card from among the cards milled this way into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SZAREKH_THE_SILENT_KING,
        "Szarekh, the Silent King",
        "{1}{B}{B}{B}",
        &["Necron"],
        3,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }
                .named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Artifact)
                            .with(Predicate::Type(vec![CardType::Creature])),
                        ObjectFilter::in_zone(FilterZone::Any).subtype("Vehicle"),
                    ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("My Will Be Done — Whenever Szarekh attacks, mill three cards. You may put an artifact creature card or Vehicle card from among the cards milled this way into your hand."),
    )
}
