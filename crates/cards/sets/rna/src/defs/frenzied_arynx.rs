use crate::helpers::*;
use crate::ids::FRENZIED_ARYNX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Frenzied Arynx: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Trample
// {4}{R}{G}: This creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENZIED_ARYNX,
        "Frenzied Arynx",
        "{2}{R}{G}",
        &["Cat", "Beast"],
        3,
        3,
    )
    .with_ability(Ability::riot())
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(vec![mana("{4}{R}{G}")], vec![], Effect::pump_self(3, 0))
            .with_text("{4}{R}{G}: This creature gets +3/+0 until end of turn."),
    )
}
