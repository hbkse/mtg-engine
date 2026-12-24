use crate::helpers::*;
use crate::ids::DEEP_SPACE_9;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Deep Space 9: When Deep Space 9 enters and at the beginning of your upkeep, exile the top four cards of your library. Put all permanent cards exiled this way onto the battlefield.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery.)
// 9+ | Creatures you control get +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEEP_SPACE_9, "Deep Space 9", "{9}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(4)),
                    }).named("exiled"),
                    Effect::put_onto_battlefield(Objects::Matching(
                        permanent_card(FilterZone::Exile).among(Objects::named("exiled")),
                    )),
                ]),
            )
            .with_text("When Deep Space 9 enters and at the beginning of your upkeep, exile the top four cards of your library. Put all permanent cards exiled this way onto the battlefield."),
        )
        .with_ability(Ability::station())
        .station_symbol(9, vec![Ability::anthem(creatures_you_control(), 3, 3)], false)
}
