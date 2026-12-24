use crate::helpers::*;
use crate::ids::THE_VISION;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// The Vision: Flying, vigilance
// Whenever you cast a noncreature spell, choose one that hasn't been chosen this turn —
// • Solar Beam — The Vision gains double strike until end of turn.
// • Density Control — The Vision gains indestructible until end of turn.
// • Technopathy — Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_VISION, "The Vision", "{4}", &["Robot", "Hero"], 2, 5)
        .also_type(CardType::Artifact)
        .legendary()
        .with_keywords(&[Flying, Vigilance])
        .with_ability(
            Ability::triggered_modal(
                Trigger::you_cast(noncreature_spell()),
                None,
                vec![
                    (vec![], Effect::gain_keyword(Objects::This, DoubleStrike)),
                    (vec![], Effect::gain_keyword(Objects::This, Indestructible)),
                    (vec![], Effect::draw(1)),
                ],
                false,
            )
            .modes_once_each_turn()
            .with_text("Whenever you cast a noncreature spell, choose one that hasn't been chosen this turn —"),
        )
}
