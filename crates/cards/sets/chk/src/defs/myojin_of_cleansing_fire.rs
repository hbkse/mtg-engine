use crate::helpers::*;
use crate::ids::MYOJIN_OF_CLEANSING_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Myojin of Cleansing Fire: Myojin of Cleansing Fire enters with a divinity counter on it if you cast it from your hand.
// Myojin of Cleansing Fire has indestructible as long as it has a divinity counter on it.
// Remove a divinity counter from Myojin of Cleansing Fire: Destroy all other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYOJIN_OF_CLEANSING_FIRE,
        "Myojin of Cleansing Fire",
        "{5}{W}{W}{W}",
        &["Spirit"],
        4,
        6,
    )
    .legendary()
    .with_ability(divinity_counter())
    .with_ability(divinity_indestructible())
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("divinity"),
                count: 1,
            }],
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().other())),
        )
        .with_text(
            "Remove a divinity counter from Myojin of Cleansing Fire: Destroy all other creatures.",
        ),
    )
}
