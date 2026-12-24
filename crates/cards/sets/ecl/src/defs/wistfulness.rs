use crate::helpers::*;
use crate::ids::WISTFULNESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Wistfulness: When this creature enters, if {G}{G} was spent to cast it, exile target artifact or enchantment an opponent controls.
// When this creature enters, if {U}{U} was spent to cast it, draw two cards, then discard a card.
// Evoke {G/U}{G/U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WISTFULNESS,
        "Wistfulness",
        "{3}{G/U}{G/U}",
        &["Elemental", "Incarnation"],
        6,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::Green),
            vec![TargetSpec::object(artifact_or_enchantment().opponent_controls())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters, if {G}{G} was spent to cast it, exile target artifact or enchantment an opponent controls."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::Blue),
            vec![],
            Effect::seq(vec![Effect::draw(2), discard(1)]),
        )
        .with_text("When this creature enters, if {U}{U} was spent to cast it, draw two cards, then discard a card."),
    )
    .evoke("{G/U}{G/U}")
}
