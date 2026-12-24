use crate::helpers::*;
use crate::ids::BUMP_IN_THE_NIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Bump in the Night: Target opponent loses 3 life.
// Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BUMP_IN_THE_NIGHT, "Bump in the Night", "{B}")
        .with_ability(Ability::flashback("{5}{R}"))
        .spell(vec![TargetSpec::opponent()], lose(3, PlayerRef::Target(0)))
}
