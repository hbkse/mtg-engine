use crate::ids::XAVIER_SAL_INFESTED_CAPTAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Xavier Sal, Infested Captain: {T}, Remove a counter from another permanent you control: Populate. Activate only as a sorcery. (Create a token that's a copy of a creature token you control.)
// {T}, Sacrifice another creature: Proliferate. Activate only as a sorcery. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XAVIER_SAL_INFESTED_CAPTAIN,
        "Xavier Sal, Infested Captain",
        "{B}{G}{U}",
        &["Human", "Fungus", "Pirate"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![
                Cost::Tap,
                Cost::remove_counters_from_one(
                    ObjectFilter::permanent().you_control().other(),
                    None,
                    1,
                ),
            ],
            vec![],
            Effect::populate(),
        )
        .with_text("{T}, Remove a counter from another permanent you control: Populate. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().you_control().other()),
            ],
            vec![],
            Effect::Proliferate,
        )
        .with_text("{T}, Sacrifice another creature: Proliferate. Activate only as a sorcery."),
    )
}
