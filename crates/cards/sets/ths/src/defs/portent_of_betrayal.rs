use crate::ids::PORTENT_OF_BETRAYAL;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Portent of Betrayal: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PORTENT_OF_BETRAYAL, "Portent of Betrayal", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
            Effect::scry(1),
        ]),
    )
}
