use crate::ids::DUEL_TACTICS;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Duel Tactics: Duel Tactics deals 1 damage to target creature. It can't block this turn.
// Flashback {1}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DUEL_TACTICS, "Duel Tactics", "{R}")
        .with_ability(Ability::flashback("{1}{R}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            ]),
        )
}
