use crate::helpers::*;
use crate::ids::MYOJIN_OF_INFINITE_RAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Myojin of Infinite Rage: Myojin of Infinite Rage enters with a divinity counter on it if you cast it from your hand.
// Myojin of Infinite Rage has indestructible as long as it has a divinity counter on it.
// Remove a divinity counter from Myojin of Infinite Rage: Destroy all lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYOJIN_OF_INFINITE_RAGE,
        "Myojin of Infinite Rage",
        "{7}{R}{R}{R}",
        &["Spirit"],
        7,
        4,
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
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().with_type(Land))),
        )
        .with_text("Remove a divinity counter from Myojin of Infinite Rage: Destroy all lands."),
    )
}
