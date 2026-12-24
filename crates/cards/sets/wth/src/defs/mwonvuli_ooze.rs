use crate::ids::MWONVULI_OOZE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Mwonvuli Ooze: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay {2} for each age counter on it.)
// Mwonvuli Ooze's power and toughness are each equal to 1 plus twice the number of age counters on it.
pub fn card() -> CardDefinition {
    let size = || {
        Amount::Plus(
            Box::new(Amount::Scaled(Box::new(Amount::age_counters()), 2)),
            1,
        )
    };
    CardDefinition::creature(MWONVULI_OOZE, "Mwonvuli Ooze", "{G}", &["Ooze"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::cumulative_upkeep("{2}"))
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: size(),
                toughness: size(),
            },
        ))
}
