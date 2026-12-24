use crate::helpers::*;
use crate::ids::YAHENNI_UNDYING_PARTISAN;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Haste, Indestructible},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Yahenni, Undying Partisan: Haste
// Whenever a creature an opponent controls dies, put a +1/+1 counter on Yahenni.
// Sacrifice another creature: Yahenni gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAHENNI_UNDYING_PARTISAN,
        "Yahenni, Undying Partisan",
        "{2}{B}",
        &["Aetherborn", "Vampire"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creature()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever a creature an opponent controls dies, put a +1/+1 counter on Yahenni.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature().other())],
            vec![],
            Effect::gain_keyword(Objects::This, Indestructible),
        )
        .with_text("Sacrifice another creature: Yahenni gains indestructible until end of turn."),
    )
}
