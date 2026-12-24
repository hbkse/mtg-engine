use crate::helpers::*;
use crate::ids::SILENCE_THE_BELIEVERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silence the Believers: Strive — This spell costs {2}{B} more to cast for each target beyond the first.
// Exile any number of target creatures and all Auras attached to them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILENCE_THE_BELIEVERS, "Silence the Believers", "{2}{B}{B}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{2}{B}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            // Rule 701.13a: the creatures and the Auras attached to them
            // are exiled at the same time.
            Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::creature().among_targets(),
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::creature().among_targets()),
            ]))),
        )
}
