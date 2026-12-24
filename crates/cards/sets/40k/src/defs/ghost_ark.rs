use crate::helpers::*;
use crate::ids::GHOST_ARK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Ghost Ark: Flying
// Repair Barge — Whenever this Vehicle becomes crewed, each artifact creature card in your graveyard gains unearth {3} until end of turn.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GHOST_ARK, "Ghost Ark", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::becomes_crewed(ObjectFilter::attached_self()),
                vec![], // Rule 611.2c: the cards there as the ability resolves.
                Effect::gain_ability(
                    Objects::Matching(
                        creature_card_in_your_graveyard()
                            .with(Predicate::Type(vec![CardType::Artifact])),
                    ),
                    Ability::unearth("{3}"),
                ),
            )
            .with_text("Repair Barge — Whenever this Vehicle becomes crewed, each artifact creature card in your graveyard gains unearth {3} until end of turn."),
        )
        .with_ability(Ability::crew(2))
}
