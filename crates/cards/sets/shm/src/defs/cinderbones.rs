use crate::helpers::*;
use crate::ids::CINDERBONES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Cinderbones: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CINDERBONES,
        "Cinderbones",
        "{2}{B}",
        &["Elemental", "Skeleton"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Wither])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}: Regenerate this creature."),
    )
}
