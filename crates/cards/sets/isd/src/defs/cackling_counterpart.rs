use crate::helpers::*;
use crate::ids::CACKLING_COUNTERPART;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Cackling Counterpart: Create a token that's a copy of target creature you control.
// Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CACKLING_COUNTERPART, "Cackling Counterpart", "{1}{U}{U}")
        .with_ability(Ability::flashback("{5}{U}{U}"))
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            token_copy(Objects::Target(0), Default::default()),
        )
}
