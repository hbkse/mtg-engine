use crate::helpers::*;
use crate::ids::ROUSE_THE_MOB;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rouse the Mob: Strive — This spell costs {2}{R} more to cast for each target beyond the first.
// Any number of target creatures each get +2/+0 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROUSE_THE_MOB, "Rouse the Mob", "{R}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{2}{R}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::EachTarget, Keyword::Trample),
            ]),
        )
}
