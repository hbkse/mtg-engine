use crate::helpers::*;
use crate::ids::AERIAL_FORMATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aerial Formation: Strive — This spell costs {2}{U} more to cast for each target beyond the first.
// Any number of target creatures each get +1/+1 and gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AERIAL_FORMATION, "Aerial Formation", "{U}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{2}{U}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
            ]),
        )
}
