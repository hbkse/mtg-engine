use crate::helpers::*;
use crate::ids::SOUL_SEARCH;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Search: Target opponent reveals their hand. You choose a nonland card from it. Exile that card. If the card's mana value is 1 or less, create a 1/1 white and black Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_SEARCH, "Soul Search", "{W}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(Land),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("taken"),
                    filter: ObjectFilter::card_in_exile().max_mana_value(1),
                },
                Effect::create_tokens(token("mkm", token_ids::SPIRIT_1_1_WHITE_BLACK), 1),
            ),
        ]),
    )
}
