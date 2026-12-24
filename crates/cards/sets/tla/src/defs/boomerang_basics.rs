use crate::helpers::nonland_permanent;
use crate::ids::BOOMERANG_BASICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boomerang Basics: Return target nonland permanent to its owner's hand. If you controlled that permanent, draw a card.
pub fn card() -> CardDefinition {
    // Who controlled it is read just before it leaves (rule 608.2h: its
    // last information on the battlefield); nothing happens in between.
    let bounce = || Effect::ReturnToHand(Objects::Target(0));
    CardDefinition::sorcery(BOOMERANG_BASICS, "Boomerang Basics", "{U}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().you_control(),
                },
                Effect::seq(vec![bounce(), Effect::draw(1)]),
                bounce(),
            ),
        )
}
