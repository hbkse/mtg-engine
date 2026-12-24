use crate::helpers::*;
use crate::ids::TAKE_FOR_A_RIDE;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Take for a Ride: Take for a Ride has flash as long as you've committed a crime this turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
// Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAKE_FOR_A_RIDE, "Take for a Ride", "{2}{R}")
        .with_ability(Ability::has_flash_as_long_as(committed_crime_this_turn()))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Haste),
            ]),
        )
}
