use crate::ids::ZALTO_FIRE_GIANT_DUKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Zalto, Fire Giant Duke: Trample
// Whenever Zalto is dealt damage, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZALTO_FIRE_GIANT_DUKE,
        "Zalto, Fire Giant Duke",
        "{3}{R}{R}",
        &["Giant", "Barbarian"],
        7,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    // Rule 701.49 / 120.
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::venture(),
        )
        .with_text("Whenever Zalto is dealt damage, venture into the dungeon."),
    )
}
