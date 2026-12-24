use crate::helpers::*;
use crate::ids::KEY_TO_THE_SIDE_DOOR;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, Supertype::Legendary};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Key to the Side-Door: {2}, {T}: Target creature can't be blocked this turn.
// {1}, {T}, Discard a legendary card with the same name as a legendary permanent you control: Draw two cards.
pub fn card() -> CardDefinition {
    // Rule 201.2: the same name as one of them (not a different name from
    // each of them).
    let same_name_as_your_legend = Predicate::Not(Box::new(Predicate::DifferentNameFrom(
        Box::new(ObjectFilter::permanent().supertype(Legendary).you_control()),
    )));
    CardDefinition::artifact(KEY_TO_THE_SIDE_DOOR, "Key to the Side-Door", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{2}, {T}: Target creature can't be blocked this turn."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::DiscardMatching(
                        ObjectFilter::card_in_hand()
                            .supertype(Legendary)
                            .with(same_name_as_your_legend),
                    ),
                ],
                vec![],
                Effect::draw(2),
            )
            .with_text("{1}, {T}, Discard a legendary card with the same name as a legendary permanent you control: Draw two cards."),
        )
}
