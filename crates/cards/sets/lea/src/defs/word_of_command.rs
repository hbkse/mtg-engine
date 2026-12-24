use crate::ids::WORD_OF_COMMAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, ForAsLongAs, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Word of Command: Look at target opponent's hand and choose a card from it. You control that player until Word of Command finishes resolving. The player plays that card if able. While doing so, the player can activate mana abilities only if they're from lands that player controls and only if mana they produce is spent to activate other mana abilities of lands the player controls and/or to play that card. If the chosen card is cast as a spell, you control the player while that spell is resolving.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WORD_OF_COMMAND, "Word of Command", "{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("chosen"),
            Effect::control_player(0, ForAsLongAs::ThisResolution),
            Effect::PlayIfAble {
                free: false,
                optional: false,
                what: Objects::named("chosen"),
                player: PlayerRef::Target(0),
                mana_from: Some(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            },
            Effect::control_player(0, ForAsLongAs::WhileItResolves(Objects::CastThisWay)),
        ]),
    )
}
