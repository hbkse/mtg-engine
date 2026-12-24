use crate::ids::ALTAC_BLOODSEEKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Altac Bloodseeker: Whenever a creature an opponent controls dies, this creature gets +2/+0 and gains first strike and haste until end of turn. (It deals combat damage before creatures without first strike, and it can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALTAC_BLOODSEEKER,
        "Altac Bloodseeker",
        "{1}{R}",
        &["Human", "Berserker"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(Objects::This, FirstStrike),
                Effect::gain_keyword(Objects::This, Haste),
            ]),
        )
        .with_text("Whenever a creature an opponent controls dies, this creature gets +2/+0 and gains first strike and haste until end of turn."),
    )
}
