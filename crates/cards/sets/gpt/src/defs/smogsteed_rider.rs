use crate::ids::SMOGSTEED_RIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Smogsteed Rider: Whenever this creature attacks, each other attacking creature gains fear until end of turn. (They can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOGSTEED_RIDER,
        "Smogsteed Rider",
        "{2}{B}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::gain_keyword(
            // A locked set of the attackers as it resolves (611.2c).
            Objects::Matching(ObjectFilter::creature().attacking().other()),
            Keyword::Fear,
        ))
        .with_text("Whenever this creature attacks, each other attacking creature gains fear until end of turn. (They can't be blocked except by artifact creatures and/or black creatures.)"),
    )
}
