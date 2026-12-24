use crate::helpers::*;
use crate::ids::HUNGRY_MEGASLOTH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Hungry Megasloth: Reach (This creature can block creatures with flying.)
// {2}, {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNGRY_MEGASLOTH,
        "Hungry Megasloth",
        "{2}{G}",
        &["Sloth", "Beast"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{2}, {T}: Put a +1/+1 counter on this creature."),
    )
}
