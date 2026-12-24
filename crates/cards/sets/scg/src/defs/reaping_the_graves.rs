use crate::helpers::*;
use crate::ids::REAPING_THE_GRAVES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reaping the Graves: Return target creature card from your graveyard to your hand.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REAPING_THE_GRAVES, "Reaping the Graves", "{2}{B}")
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::storm())
}
