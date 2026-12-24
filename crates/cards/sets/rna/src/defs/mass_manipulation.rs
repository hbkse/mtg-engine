use crate::ids::MASS_MANIPULATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mass Manipulation: Gain control of X target creatures and/or planeswalkers.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MASS_MANIPULATION, "Mass Manipulation", "{X}{X}{U}{U}{U}{U}").spell(
        vec![TargetSpec::creature_or_planeswalker().exactly(Amount::X)],
        Effect::GainControl {
            what: Objects::EachTarget,
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}
