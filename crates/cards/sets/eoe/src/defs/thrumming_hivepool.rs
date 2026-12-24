use crate::helpers::*;
use crate::ids::THRUMMING_HIVEPOOL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thrumming Hivepool: Affinity for Slivers (This spell costs {1} less to cast for each Sliver you control.)
// Slivers you control have double strike and haste.
// At the beginning of your upkeep, create two 1/1 colorless Sliver creature tokens.
pub fn card() -> CardDefinition {
    let slivers = || ObjectFilter::permanent().subtype("Sliver").you_control();
    CardDefinition::artifact(THRUMMING_HIVEPOOL, "Thrumming Hivepool", "{6}")
        .with_ability(Ability::Affinity(slivers()))
        .with_ability(Ability::grant(slivers(), Keyword::DoubleStrike))
        .with_ability(Ability::grant(slivers(), Keyword::Haste))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::create_tokens(token("eoe", token_ids::SLIVER), 2),
            )
            .with_text(
                "At the beginning of your upkeep, create two 1/1 colorless Sliver creature tokens.",
            ),
        )
}
