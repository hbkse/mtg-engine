use crate::helpers::*;
use crate::ids::GREAT_INTELLIGENCES_PLAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Great Intelligence's Plan: Draw three cards. Then target opponent faces a villainous choice — They discard three cards, or you may cast a spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        GREAT_INTELLIGENCES_PLAN,
        "Great Intelligence's Plan",
        "{4}{U}{B}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::faces_villainous_choice(
                PlayerRef::Target(0),
                [
                    (
                        "They discard three cards",
                        discard_for(3, PlayerRef::ThatPlayer),
                    ),
                    (
                        "You may cast a spell from your hand without paying its mana cost",
                        Effect::cast_any_number(
                            Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                            true,
                        )
                        .cast_up_to(1),
                    ),
                ],
            ),
        ]),
    )
}
