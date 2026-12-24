use crate::helpers::*;
use crate::ids::VRASKA_SOUL_OF_STONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Vraska, Soul of Stone: Artifact creatures you control have vigilance. Whenever you cast a noncreature spell, create a 1/1 colorless Sculpture Treasure artifact creature token with "{T}, Sacrifice this token: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VRASKA_SOUL_OF_STONE,
        "Vraska, Soul of Stone",
        "{U}{R}{W}",
        &["Gorgon", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(
        // "Artifact creatures": both types.
        ObjectFilter::creature()
            .you_control()
            .any_of(vec![ObjectFilter::permanent().with_type(CardType::Artifact)]),
        Vigilance,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().not_type(CardType::Creature)),
            vec![],
            Effect::create_tokens(token("fra", token_ids::SCULPTURE_TREASURE), 1),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 colorless Sculpture Treasure artifact creature token with \"{T}, Sacrifice this token: Add one mana of any color.\""),
    )
}
