use crate::helpers::*;
use crate::ids::LARVAL_SCOUTLANDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Larval Scoutlander: When this Spacecraft enters, you may sacrifice a land or Lander. If you do, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LARVAL_SCOUTLANDER, "Larval Scoutlander", "{2}{G}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(3, 3)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().you_control().any_of(vec![
                        ObjectFilter::permanent().with_type(Land),
                        ObjectFilter::permanent().subtype("Lander"),
                    ]),
                },
                then: Some(Box::new(search_basic_lands(
                    2,
                    CardDestination::BattlefieldTapped,
                ))),
                otherwise: None,
            })
            .with_text("When this Spacecraft enters, you may sacrifice a land or Lander. If you do, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle."),
        )
        .with_ability(Ability::station())
        .station_symbol(7, vec![Ability::Keyword(Keyword::Flying)], true)
}
