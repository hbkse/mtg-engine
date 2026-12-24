use crate::ids::RECALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Recall: Discard X cards, then return a card from your graveyard to your hand for each card discarded this way. Exile Recall.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECALL, "Recall", "{X}{X}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::X),
            }
            .named("discarded"),
            // Rule 608.2c: once per card discarded this way.
            Effect::Repeat {
                times: Amount::named("discarded"),
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard().you_control(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                }),
            },
            Effect::exile(Objects::This),
        ]),
    )
}
