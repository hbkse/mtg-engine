use crate::helpers::*;
use crate::ids::GIANT_KILLER_CHOP_DOWN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Giant Killer: {1}{W}, {T}: Tap target creature.
// // Chop Down: Destroy target creature with power 4 or greater. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_KILLER_CHOP_DOWN,
        "Giant Killer",
        "{W}",
        &["Human", "Peasant"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}: Tap target creature."),
    )
    .with_adventure(
        CardDefinition::instant(GIANT_KILLER_CHOP_DOWN, "Chop Down", "{2}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
                Effect::Destroy(Objects::Target(0)),
            ),
    )
}
