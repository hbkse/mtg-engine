use crate::helpers::{ANY_COLOR, mana};
use crate::ids::SONIC_SCREWDRIVER;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sonic Screwdriver: {T}: Add one mana of any color.
// {1}, {T}: Untap another target artifact.
// {2}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// {3}, {T}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SONIC_SCREWDRIVER, "Sonic Screwdriver", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .other(),
                )],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Untap another target artifact."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::scry(1))
                .with_text("{2}, {T}: Scry 1."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{3}, {T}: Target creature can't be blocked this turn."),
        )
}
