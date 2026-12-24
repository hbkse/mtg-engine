use crate::helpers::*;
use crate::ids::POLYRAPTOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Polyraptor: Enrage — Whenever this creature is dealt damage, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POLYRAPTOR, "Polyraptor", "{6}{G}{G}", &["Dinosaur"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                token_copy(Objects::This, CopyExceptions::default()),
            )
            .with_text("Enrage — Whenever this creature is dealt damage, create a token that's a copy of this creature."),
        )
}
