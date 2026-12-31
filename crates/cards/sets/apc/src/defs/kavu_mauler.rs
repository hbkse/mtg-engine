use crate::helpers::*;
use crate::ids::KAVU_MAULER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kavu Mauler: Trample
// Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Kavu.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the number is counted as the ability resolves.
    let others = || {
        count(
            ObjectFilter::permanent()
                .subtype("Kavu")
                .attacking()
                .other(),
        )
    };
    CardDefinition::creature(KAVU_MAULER, "Kavu Mauler", "{4}{G}{G}", &["Kavu"], 4, 4)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: others(),
            toughness: others(),
        })
        .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Kavu."),
    )
}
