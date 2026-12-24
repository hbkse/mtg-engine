use crate::helpers::*;
use crate::ids::VERDANT_COMMAND;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Verdant Command: Choose two —
// • Target player creates two tapped 1/1 green Squirrel creature tokens.
// • Counter target loyalty ability of a planeswalker.
// • Exile target card from a graveyard.
// • Target player gains 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VERDANT_COMMAND, "Verdant Command", "{1}{G}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::player()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("mh2", token_ids::SQUIRREL),
                    Amount::Fixed(2),
                )
                .tokens_tapped(),
            ),
            (
                vec![TargetSpec::with_filter(
                    TargetFilter::stack_ability(ControllerFilter::Any)
                        .loyalty_only()
                        .from_source(planeswalker()),
                )],
                Effect::counter(0),
            ),
            (
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::player()],
                Effect::GainLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(3),
                },
            ),
        ],
    )
}
