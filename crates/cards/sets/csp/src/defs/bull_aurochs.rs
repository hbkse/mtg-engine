use crate::helpers::*;
use crate::ids::BULL_AUROCHS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bull Aurochs: Trample
// Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BULL_AUROCHS, "Bull Aurochs", "{1}{G}", &["Aurochs"], 2, 1)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            // Rule 608.2h: the number is counted as the ability resolves.
            Ability::when_attacks(Effect::Pump {
                what: Objects::This,
                power: count(
                    ObjectFilter::permanent()
                        .subtype("Aurochs")
                        .attacking()
                        .other(),
                ),
                toughness: Amount::Fixed(0),
            })
            .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs."),
        )
}
