use crate::helpers::*;
use crate::ids::HUNGERING_YETI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Hungering Yeti: As long as you control a green or blue permanent, you may cast this spell as though it had flash. (You may cast it any time you could cast an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNGERING_YETI, "Hungering Yeti", "{4}{R}", &["Yeti"], 4, 4)
        .with_ability(Ability::FlashIf(you_control_one(
            ObjectFilter::permanent()
                .color(Color::Green)
                .color(Color::Blue),
        )))
}
