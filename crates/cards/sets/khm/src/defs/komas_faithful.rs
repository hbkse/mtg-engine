use crate::ids::KOMAS_FAITHFUL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Koma's Faithful: Lifelink
// When this creature dies, each player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOMAS_FAITHFUL,
        "Koma's Faithful",
        "{2}{B}",
        &["Elf", "Cleric"],
        3,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::when_dies(Effect::Mill {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature dies, each player mills three cards."),
    )
}
