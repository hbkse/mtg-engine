use crate::ids::VENARIAN_GLIMMER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Venarian Glimmer: Target player reveals their hand. You choose a nonland card with mana value X or less from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VENARIAN_GLIMMER, "Venarian Glimmer", "{X}{U}").spell(
        vec![TargetSpec::player()],
        // Rule 701.9a: a card chosen from a hand into the graveyard is
        // discarded.
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand()
                .not_type(CardType::Land)
                .max_mana_value_amount(Amount::X),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
