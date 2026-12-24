use crate::helpers::*;
use crate::ids::LOYAL_CATHAR_UNHALLOWED_CATHAR;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Loyal Cathar: Vigilance
// When this creature dies, return it to the battlefield transformed under your control at the beginning of the next end step.
// // Unhallowed Cathar: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOYAL_CATHAR_UNHALLOWED_CATHAR, "Loyal Cathar", "{W}{W}", &["Human", "Soldier"], 2, 2)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::when_dies(at_next_end_step(Effect::put_onto_battlefield_transformed(
                Objects::This,
                PlayerRef::Controller,
                None,
            )))
            .with_text("When this creature dies, return it to the battlefield transformed under your control at the beginning of the next end step."),
        )
        .with_back_face(
            CardDefinition::creature(LOYAL_CATHAR_UNHALLOWED_CATHAR, "Unhallowed Cathar", "", &["Zombie", "Soldier"], 2, 1)
                .with_color_indicator(&[Color::Black])
                .with_ability(Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::attached_self(),
                    restriction: Restriction::CantBlock,
                })),
        )
}
