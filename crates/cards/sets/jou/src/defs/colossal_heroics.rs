use crate::helpers::*;
use crate::ids::COLOSSAL_HEROICS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Colossal Heroics: Strive — This spell costs {1}{G} more to cast for each target beyond the first.
// Any number of target creatures each get +2/+2 until end of turn. Untap those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COLOSSAL_HEROICS, "Colossal Heroics", "{2}{G}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{1}{G}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                Effect::Untap(Objects::EachTarget),
            ]),
        )
}
