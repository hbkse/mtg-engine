use crate::ids::SHADOWCLOAK_VAMPIRE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Shadowcloak Vampire: Pay 2 life: This creature gains flying until end of turn. (It can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOWCLOAK_VAMPIRE,
        "Shadowcloak Vampire",
        "{4}{B}",
        &["Vampire"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::gain_ability(Objects::This, Ability::Keyword(Flying)),
        )
        .with_text("Pay 2 life: This creature gains flying until end of turn."),
    )
}
