use crate::ids::ELKIN_BOTTLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::mana::ManaCost;

// Elkin Bottle: {3}, {T}: Exile the top card of your library. Until the beginning of your next upkeep, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELKIN_BOTTLE, "Elkin Bottle", "{3}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{3}").unwrap()), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                // Rule 611.2a.
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::YourNextUpkeep,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("{3}, {T}: Exile the top card of your library. Until the beginning of your next upkeep, you may play that card."),
    )
}
