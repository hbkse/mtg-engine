use crate::helpers::*;
use crate::ids::OAKSHADE_STALKER_MOONLIT_AMBUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Oakshade Stalker: You may cast this spell as though it had flash if you pay {2} more to cast it.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Moonlit Ambusher: Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OAKSHADE_STALKER_MOONLIT_AMBUSHER,
        "Oakshade Stalker",
        "{2}{G}",
        &["Human", "Ranger", "Werewolf"],
        3,
        3,
    )
    .with_ability(Ability::FlashIfPaying(cost("{2}")))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            OAKSHADE_STALKER_MOONLIT_AMBUSHER,
            "Moonlit Ambusher",
            "",
            &["Werewolf"],
            6,
            3,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::nightbound()),
    )
}
