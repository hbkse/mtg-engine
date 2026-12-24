use crate::helpers::*;
use crate::ids::TEMPORARY_INSANITY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Temporary Insanity: Untap target creature with power less than the number of cards in your graveyard and gain control of it until end of turn. That creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEMPORARY_INSANITY, "Temporary Insanity", "{3}{R}")
        // "Less than": at most one fewer.
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::Plus(
                    Box::new(count(ObjectFilter::card_in_graveyard().you_own())),
                    -1,
                )),
            )],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
}
