use crate::helpers::*;
use crate::ids::KINDRED_SUMMONS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Kindred Summons: Choose a creature type. Reveal cards from the top of your library until you reveal X creature cards of the chosen type, where X is the number of creatures you control of that type. Put those cards onto the battlefield, then shuffle the rest of the revealed cards into your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KINDRED_SUMMONS, "Kindred Summons", "{5}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .chosen_type(),
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                // Rule 608.2h: counted once the type is chosen.
                count: Some(count(creatures_you_control().chosen_type())),
                choose: None,
            },
        ]),
    )
}
