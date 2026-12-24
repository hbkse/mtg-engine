use crate::helpers::*;
use crate::ids::SPREADING_INSURRECTION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Spreading Insurrection: Gain control of target creature you don't control until end of turn. Untap that creature. It gains haste until end of turn.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPREADING_INSURRECTION, "Spreading Insurrection", "{4}{R}")
        .spell(
            vec![TargetSpec::object(opponents_creature())],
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
        .with_ability(Ability::storm())
}
