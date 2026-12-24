use crate::ids::FALSE_PEACE;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// False Peace: Target player skips all combat phases of their next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FALSE_PEACE, "False Peace", "{W}").spell(
        vec![TargetSpec::player()],
        // Rules 500.11 / 614.10: every combat phase of that turn.
        Effect::ForAsLongAs {
            condition: ForAsLongAs::DuringNextTurn(PlayerRef::Target(0)),
            effect: Box::new(Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::SkipCombatPhases { who: Who::You },
            )),
        },
    )
}
