use crate::helpers::ice_age::may_draw_up_to;
use crate::ids::FATAL_LORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Fatal Lore: An opponent chooses one —
// • You draw three cards.
// • You destroy up to two target creatures that player controls. They can't be regenerated. That player draws up to three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FATAL_LORE, "Fatal Lore", "{2}{B}{B}")
        .modal(vec![
            (vec![], Effect::draw(3)),
            (
                vec![
                    TargetSpec::object(
                        ObjectFilter::creature().controlled_by(ControllerFilter::Opponent),
                    )
                    .up_to(Amount::Fixed(2)),
                ],
                Effect::seq(vec![
                    Effect::destroy_no_regeneration(Objects::EachTarget),
                    may_draw_up_to(PlayerRef::EachOpponent, 3),
                ]),
            ),
        ])
        .modes_chosen_by_opponent()
}
