use crate::helpers::*;
use crate::ids::LANTERN_OF_THE_LOST;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lantern of the Lost: When this artifact enters, exile target card from a graveyard.
// {1}, {T}, Exile this artifact: Exile all cards from all graveyards, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LANTERN_OF_THE_LOST, "Lantern of the Lost", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("When this artifact enters, exile target card from a graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
                    Effect::draw(1),
                ]),
            )
            .with_text("{1}, {T}, Exile this artifact: Exile all cards from all graveyards, then draw a card."),
        )
}
