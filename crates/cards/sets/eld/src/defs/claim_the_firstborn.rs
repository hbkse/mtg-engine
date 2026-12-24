use crate::ids::CLAIM_THE_FIRSTBORN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Claim the Firstborn: Gain control of target creature with mana value 3 or less until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLAIM_THE_FIRSTBORN, "Claim the Firstborn", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value(3),
        )],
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
