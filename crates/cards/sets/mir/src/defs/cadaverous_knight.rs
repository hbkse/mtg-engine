use crate::helpers::*;
use crate::ids::CADAVEROUS_KNIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Cadaverous Knight: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {1}{B}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CADAVEROUS_KNIGHT,
        "Cadaverous Knight",
        "{2}{B}",
        &["Zombie", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}{B}: Regenerate this creature."),
    )
}
