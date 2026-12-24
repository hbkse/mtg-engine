use crate::helpers::*;
use crate::ids::SPRITE_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sprite Dragon: Flying, haste
// Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRITE_DRAGON,
        "Sprite Dragon",
        "{U}{R}",
        &["Faerie", "Dragon"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on this creature."),
    )
}
