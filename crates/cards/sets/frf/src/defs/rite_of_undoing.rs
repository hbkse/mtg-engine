use crate::helpers::*;
use crate::ids::RITE_OF_UNDOING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rite of Undoing: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Return target nonland permanent you control and target nonland permanent you don't control to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RITE_OF_UNDOING, "Rite of Undoing", "{4}{U}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![
                TargetSpec::object(nonland_permanent().you_control()),
                TargetSpec::object(nonland_permanent().opponent_controls()),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
