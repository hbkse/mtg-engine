use crate::helpers::*;
use crate::ids::SYNTHETIC_DESTINY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Synthetic Destiny: Exile all creatures you control. At the beginning of the next end step, reveal cards from the top of your library until you reveal that many creature cards, put all creature cards revealed this way onto the battlefield, then shuffle the rest of the revealed cards into your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYNTHETIC_DESTINY, "Synthetic Destiny", "{4}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(creatures_you_control())).named("exiled"),
            // Rule 603.7c: "that many" is the number exiled.
            at_next_end_step(Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                count: Some(Amount::named("exiled")),
                choose: None,
            }),
        ]),
    )
}
