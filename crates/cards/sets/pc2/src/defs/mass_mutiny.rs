use crate::helpers::*;
use crate::ids::MASS_MUTINY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mass Mutiny: For each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASS_MUTINY, "Mass Mutiny", "{3}{R}{R}").spell(
        vec![TargetSpec::object(opponents_creatures()).up_to(Amount::Fixed(1))],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ]),
    )
}
