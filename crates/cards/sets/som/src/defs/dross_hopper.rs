use crate::ids::DROSS_HOPPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dross Hopper: Sacrifice a creature: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROSS_HOPPER,
        "Dross Hopper",
        "{1}{B}",
        &["Phyrexian", "Insect", "Horror"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Sacrifice a creature: This creature gains flying until end of turn."),
    )
}
