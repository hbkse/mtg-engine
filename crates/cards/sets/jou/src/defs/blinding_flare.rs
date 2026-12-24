use crate::helpers::*;
use crate::ids::BLINDING_FLARE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blinding Flare: Strive — This spell costs {R} more to cast for each target beyond the first.
// Any number of target creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLINDING_FLARE, "Blinding Flare", "{R}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{R}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        )
}
