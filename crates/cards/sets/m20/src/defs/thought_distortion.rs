use crate::ids::THOUGHT_DISTORTION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Thought Distortion: This spell can't be countered.
// Target opponent reveals their hand. Exile all noncreature, nonland cards from that player's hand and graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THOUGHT_DISTORTION, "Thought Distortion", "{4}{B}{B}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                // Rule 701.20a: revealing shows the cards to every player.
                Effect::Reveal(Objects::Matching(
                    ObjectFilter::card_in_hand().controlled_by_target(0),
                )),
                Effect::exile(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .controlled_by_target(0)
                        .not_type(Creature)
                        .not_type(Land)
                        .any_of(vec![
                            ObjectFilter::card_in_hand(),
                            ObjectFilter::card_in_graveyard(),
                        ]),
                )),
            ]),
        )
}
