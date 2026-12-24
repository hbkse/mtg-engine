use crate::helpers::*;
use crate::ids::NAHIRI_FORGED_IN_FURY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nahiri, Forged in Fury: Affinity for Equipment (This spell costs {1} less to cast for each Equipment you control.)
// Whenever an equipped creature you control attacks, exile the top card of your library. You may play that card this turn. You may cast Equipment spells this way without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAHIRI_FORGED_IN_FURY,
        "Nahiri, Forged in Fury",
        "{4}{R}{W}",
        &["Kor", "Artificer"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().subtype("Equipment"),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().equipped(true)),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                // Rule 601.3: you may play that card this turn; and a second
                // permission, for Equipment spells only, without paying
                // their mana costs (118.9): the player casts it by either.
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: true,
                    terms: PlayTerms {
                        spells: Some(ObjectFilter::spell().subtype("Equipment")),
                        ..PlayTerms::default()
                    },
                },
            ]),
        )
        .with_text("Whenever an equipped creature you control attacks, exile the top card of your library. You may play that card this turn. You may cast Equipment spells this way without paying their mana costs."),
    )
}
