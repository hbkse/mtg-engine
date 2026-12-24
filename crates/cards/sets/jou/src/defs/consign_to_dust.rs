use crate::helpers::*;
use crate::ids::CONSIGN_TO_DUST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Consign to Dust: Strive — This spell costs {2}{G} more to cast for each target beyond the first.
// Destroy any number of target artifacts and/or enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSIGN_TO_DUST, "Consign to Dust", "{2}{G}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{2}{G}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment()).any_number()],
            Effect::Destroy(Objects::EachTarget),
        )
}
