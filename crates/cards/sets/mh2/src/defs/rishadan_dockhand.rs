use crate::helpers::mana;
use crate::ids::RISHADAN_DOCKHAND;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rishadan Dockhand: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// {1}, {T}: Tap target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RISHADAN_DOCKHAND,
        "Rishadan Dockhand",
        "{U}",
        &["Merfolk"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Tap target land."),
    )
}
