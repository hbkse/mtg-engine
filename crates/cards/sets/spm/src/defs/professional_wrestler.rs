use crate::helpers::*;
use crate::ids::PROFESSIONAL_WRESTLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Professional Wrestler: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// This creature can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROFESSIONAL_WRESTLER,
        "Professional Wrestler",
        "{3}{G}",
        &["Human", "Warrior", "Performer"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("spm", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
}
