use crate::helpers::*;
use crate::ids::SLY_REQUISITIONER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sly Requisitioner: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Whenever a nontoken artifact you control is put into a graveyard from the battlefield, create a 1/1 colorless Servo artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLY_REQUISITIONER,
        "Sly Requisitioner",
        "{4}{B}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(Ability::improvise())
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .token(false),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::create_tokens(token("aer", token_ids::SERVO), 1),
        )
        .with_text("Whenever a nontoken artifact you control is put into a graveyard from the battlefield, create a 1/1 colorless Servo artifact creature token."),
    )
}
