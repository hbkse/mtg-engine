use crate::helpers::*;
use crate::ids::MOLDGRAF_MILLIPEDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Moldgraf Millipede: When this creature enters, mill three cards, then put a +1/+1 counter on this creature for each creature card in your graveyard. (To mill three cards, put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOLDGRAF_MILLIPEDE, "Moldgraf Millipede", "{4}{G}", &["Insect", "Horror"], 2, 2).with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: count(creature_card_in_your_graveyard()),
            },
        ]))
        .with_text("When this creature enters, mill three cards, then put a +1/+1 counter on this creature for each creature card in your graveyard."),
    )
}
