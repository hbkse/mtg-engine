use crate::ids::IVORY_GIANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Ivory Giant: When this creature enters, tap all nonwhite creatures.
// Suspend 5—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with five time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(IVORY_GIANT, "Ivory Giant", "{5}{W}{W}", &["Giant"], 3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Tap(Objects::Matching(
                    ObjectFilter::creature().not_color(Color::White),
                )),
            )
            .with_text("When this creature enters, tap all nonwhite creatures."),
        )
        .suspend(5, "{W}")
}
