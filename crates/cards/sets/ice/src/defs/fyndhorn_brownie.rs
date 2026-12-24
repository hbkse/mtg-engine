use crate::helpers::*;
use crate::ids::FYNDHORN_BROWNIE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fyndhorn Brownie: {2}{G}, {T}: Untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FYNDHORN_BROWNIE,
        "Fyndhorn Brownie",
        "{2}{G}",
        &["Ouphe"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{2}{G}, {T}: Untap target creature."),
    )
}
