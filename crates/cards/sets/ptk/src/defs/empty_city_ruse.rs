use crate::ids::EMPTY_CITY_RUSE;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Empty City Ruse: Target opponent skips all combat phases of their next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMPTY_CITY_RUSE, "Empty City Ruse", "{W}").spell(
        vec![TargetSpec::opponent()],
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
