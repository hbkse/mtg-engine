use crate::helpers::*;
use crate::ids::PHALANX_FORMATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phalanx Formation: Strive — This spell costs {1}{W} more to cast for each target beyond the first.
// Any number of target creatures each gain double strike until end of turn. (They deal both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PHALANX_FORMATION, "Phalanx Formation", "{2}{W}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{1}{W}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::gain_keyword(Objects::EachTarget, Keyword::DoubleStrike),
        )
}
