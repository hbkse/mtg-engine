use crate::helpers::*;
use crate::ids::CELEBRATE_THE_MOUNTAIN_KING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Celebrate the Mountain-king: When this enchantment enters, for each opponent, exile up to one target nonland permanent that player controls until this enchantment leaves the battlefield.
// When this enchantment enters, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        CELEBRATE_THE_MOUNTAIN_KING,
        "Celebrate the Mountain-king",
        "{3}{W}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).one_per_controller()],
            Effect::Exile {
                what: Objects::EachTarget,
                until_source_leaves: true,
            },
        )
        .with_text("When this enchantment enters, for each opponent, exile up to one target nonland permanent that player controls until this enchantment leaves the battlefield."),
    )
    .with_ability(Ability::when_enters(Effect::recruit()).with_text(
        "When this enchantment enters, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)",
    ))
}
