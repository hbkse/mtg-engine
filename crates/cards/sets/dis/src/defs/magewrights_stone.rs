use crate::helpers::*;
use crate::ids::MAGEWRIGHTS_STONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magewright's Stone: {1}, {T}: Untap target creature that has an activated ability with {T} in its cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MAGEWRIGHTS_STONE, "Magewright's Stone", "{2}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            // Rules 602.1 / 107.5.
            vec![TargetSpec::object(
                ObjectFilter::creature().with_tap_ability(),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text(
            "{1}, {T}: Untap target creature that has an activated ability with {T} in its cost.",
        ),
    )
}
