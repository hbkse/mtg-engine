use crate::helpers::*;
use crate::ids::LEGIONS_TO_ASHES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Legions to Ashes: Exile target nonland permanent an opponent controls and all tokens that player controls with the same name as that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LEGIONS_TO_ASHES, "Legions to Ashes", "{1}{W}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .not_type(mtg_engine_core::card::CardType::Land)
                .opponent_controls(),
        )],
        // One exile of the target and the tokens together (they leave at
        // once, rule 701.13a).
        Effect::exile(target_and_namesakes(
            ObjectFilter::permanent()
                .token(true)
                .controlled_by_target_or_its_controller(0),
        )),
    )
}
