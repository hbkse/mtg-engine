use crate::ids::DEMONIC_DREAD;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Demonic Dread: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMONIC_DREAD, "Demonic Dread", "{1}{B}{R}")
        .with_ability(Ability::cascade())
        .spell(
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
}
