use crate::helpers::*;
use crate::ids::IN_THRALL_TO_THE_PIT;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// In Thrall to the Pit: Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
// Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If this spell was kicked, sacrifice that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IN_THRALL_TO_THE_PIT, "In Thrall to the Pit", "{3}{R}")
        .with_ability(Ability::kicker("{2}{B}"))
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
                Effect::when(
                    Condition::Kicked,
                    at_next_end_step(Effect::sacrifice(Objects::Target(0))),
                ),
            ]),
        )
}
