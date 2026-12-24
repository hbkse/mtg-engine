use crate::ids::TRANSWARP_HUB;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Transwarp Hub: When this Spacecraft enters, mill five cards. You may put up to two artifact cards from among them into your hand.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery.)
// 3+ | {T}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRANSWARP_HUB, "Transwarp Hub", "{2}{U}")
        .with_subtypes(&["Spacecraft"])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(5),
                }
                .named("milled"),
                // Rule 701.17c: the cards milled this way, wherever they went.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]))
            .with_text("When this Spacecraft enters, mill five cards. You may put up to two artifact cards from among them into your hand."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            3,
            vec![
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                )
                .with_text("{T}: Target creature can't be blocked this turn."),
            ],
            false,
        )
}
