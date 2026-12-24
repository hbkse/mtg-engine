use crate::helpers::*;
use crate::ids::PRESENCE_OF_THE_WISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Presence of the Wise: You gain 2 life for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRESENCE_OF_THE_WISE, "Presence of the Wise", "{2}{W}{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(count(ObjectFilter::card_in_hand().you_control())),
                2,
            ),
        },
    )
}
