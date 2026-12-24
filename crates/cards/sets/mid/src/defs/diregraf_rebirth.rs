use crate::helpers::*;
use crate::ids::DIREGRAF_REBIRTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Diregraf Rebirth: This spell costs {1} less to cast for each creature that died this turn.
// Return target creature card from your graveyard to the battlefield.
// Flashback {5}{B}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIREGRAF_REBIRTH, "Diregraf Rebirth", "{3}{B}{G}")
        .with_ability(Ability::CostsLessBy(Amount::creatures_died_this_turn()))
        .with_ability(Ability::flashback("{5}{B}{G}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
}
