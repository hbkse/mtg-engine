use crate::helpers::*;
use crate::ids::MASS_POLYMORPH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Mass Polymorph: Exile all creatures you control, then reveal cards from the top of your library until you reveal that many creature cards. Put all creature cards revealed this way onto the battlefield, then shuffle the rest of the revealed cards into your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASS_POLYMORPH, "Mass Polymorph", "{5}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(creatures_you_control())).named("exiled"),
            // Rule 701.20a: "that many" is the number exiled (608.2h:
            // computed as it begins); the rest stay in the library, which
            // is shuffled.
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                count: Some(Amount::named("exiled")),
                choose: None,
            },
        ]),
    )
}
