use crate::helpers::*;
use crate::ids::SEEKER_OF_THE_WAY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Seeker of the Way: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever you cast a noncreature spell, this creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEKER_OF_THE_WAY,
        "Seeker of the Way",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("Whenever you cast a noncreature spell, this creature gains lifelink until end of turn."),
    )
}
