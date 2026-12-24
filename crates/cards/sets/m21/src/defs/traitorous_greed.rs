use crate::helpers::*;
use crate::ids::TRAITOROUS_GREED;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Traitorous Greed: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Add two mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAITOROUS_GREED, "Traitorous Greed", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 2,
            }),
        ]),
    )
}
