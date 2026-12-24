use crate::helpers::*;
use crate::ids::LEGIONS_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Legion's End: Exile target creature an opponent controls with mana value 2 or less and all other creatures that player controls with the same name as that creature. Then that player reveals their hand and exiles all cards with that name from their hand and graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LEGIONS_END, "Legion's End", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .opponent_controls()
                .max_mana_value(2),
        )],
        Effect::seq(vec![
            // The target and every creature of its controller's sharing its
            // name, together (rule 201.2).
            Effect::exile(target_and_namesakes(
                ObjectFilter::creature().controlled_by_target_or_its_controller(0),
            )),
            // Rule 701.20a: that player reveals their hand.
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().controlled_by_target_or_its_controller(0),
            )),
            Effect::exile(Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any)
                    .owned_by(ControllerFilter::TargetPlayerOrController(0))
                    .same_name_as_target(0)
                    .any_of(vec![
                        ObjectFilter::card_in_hand(),
                        ObjectFilter::card_in_graveyard(),
                    ]),
            )),
        ]),
    )
}
