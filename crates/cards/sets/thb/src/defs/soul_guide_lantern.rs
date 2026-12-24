use crate::helpers::*;
use crate::ids::SOUL_GUIDE_LANTERN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul-Guide Lantern: When this artifact enters, exile target card from a graveyard. {T}, Sacrifice this artifact: Exile each opponent's graveyard. {1}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOUL_GUIDE_LANTERN, "Soul-Guide Lantern", "{1}")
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
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().opponent_controls(),
                )),
            )
            .with_text("{T}, Sacrifice this artifact: Exile each opponent's graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
