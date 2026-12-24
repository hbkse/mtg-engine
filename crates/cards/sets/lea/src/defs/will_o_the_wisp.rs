use crate::helpers::*;
use crate::ids::WILL_O_THE_WISP;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Will-o'-the-Wisp: Flying (This creature can't be blocked except by creatures with flying or reach.)
// {B}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILL_O_THE_WISP,
        "Will-o'-the-Wisp",
        "{B}",
        &["Spirit"],
        0,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
