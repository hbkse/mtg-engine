use crate::ids::COMPELLED_DUEL;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Compelled Duel: Target creature gets +3/+3 until end of turn and must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COMPELLED_DUEL, "Compelled Duel", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
        ]),
    )
}
