use crate::helpers::*;
use crate::ids::MOMOS_HEIST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Momo's Heist: Gain control of target artifact. Untap it. It gains haste. At the beginning of the next end step, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOMOS_HEIST, "Momo's Heist", "{2}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            Effect::Untap(Objects::Target(0)),
            // No duration is given: it lasts (rule 611.2a).
            gains_keyword_indefinitely(Objects::Target(0), Keyword::Haste),
            at_next_end_step(Effect::sacrifice(Objects::Target(0))),
        ]),
    )
}
