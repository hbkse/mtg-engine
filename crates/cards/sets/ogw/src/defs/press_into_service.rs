use crate::ids::PRESS_INTO_SERVICE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::{Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Press into Service: Support 2. (Put a +1/+1 counter on each of up to two target creatures.)
// Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    // Rule 701.41a: the support targets come first (0 and 1).
    let mut targets = TargetSpec::support(2, false);
    targets.extend([TargetSpec::creature().separate_word()]);
    CardDefinition::sorcery(PRESS_INTO_SERVICE, "Press into Service", "{4}{R}").spell(
        targets,
        Effect::seq(vec![
            Effect::support(2),
            Effect::GainControl {
                what: Objects::Target(2),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(2)),
            Effect::gain_keyword(Objects::Target(2), Keyword::Haste),
        ]),
    )
}
