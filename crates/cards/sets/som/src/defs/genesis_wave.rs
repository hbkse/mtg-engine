use crate::helpers::*;
use crate::ids::GENESIS_WAVE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Genesis Wave: Reveal the top X cards of your library. You may put any number of permanent cards with mana value X or less from among them onto the battlefield. Then put all cards revealed this way that weren't put onto the battlefield into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GENESIS_WAVE, "Genesis Wave", "{X}{G}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::reveal_top(Amount::X),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::X),
                filter: ObjectFilter::card_in_library()
                    .any_type(&CardType::PERMANENT_TYPES)
                    .max_mana_value_amount(Amount::X),
                min: 0,
                max: 999,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ]),
    )
}
