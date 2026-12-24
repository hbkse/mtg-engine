use crate::helpers::*;
use crate::ids::RESTART_SEQUENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Restart Sequence: Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESTART_SEQUENCE, "Restart Sequence", "{3}{B}")
        .with_ability(Ability::freerunning("{1}{B}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
}
