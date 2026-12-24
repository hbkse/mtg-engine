use crate::helpers::*;
use crate::ids::WAR_SCREECHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// War Screecher: Flying
// {5}{W}, {T}: Other creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAR_SCREECHER, "War Screecher", "{1}{W}", &["Bird"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{5}{W}"), Cost::Tap],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control().other()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("{5}{W}, {T}: Other creatures you control get +1/+1 until end of turn."),
        )
}
