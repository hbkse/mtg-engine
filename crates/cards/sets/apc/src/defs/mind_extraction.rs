use crate::helpers::*;
use crate::ids::MIND_EXTRACTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{LastObjects, ObjectFilter, Predicate, SharedQuality, TargetSpec};

// Mind Extraction: As an additional cost to cast this spell, sacrifice a creature.
// Target player reveals their hand and discards all cards of each of the sacrificed creature's colors.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(MIND_EXTRACTION, "Mind Extraction", "{2}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Reveal(Objects::Matching(hand())),
                // Rule 608.2h: its colors as it last existed.
                Effect::DiscardObjects(Objects::Matching(hand().shares(
                    SharedQuality::Color,
                    ObjectFilter::permanent().among(Objects::PaidForCost),
                ))),
            ]),
        )
}
