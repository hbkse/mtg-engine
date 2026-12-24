use crate::helpers::*;
use crate::ids::QUESTING_DRUID_SEEK_THE_BEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Objects, PlayUntil};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Questing Druid: Whenever you cast a spell that's white, blue, black, or red, put a +1/+1 counter on this creature.
// // Seek the Beast: Exile the top two cards of your library. Until your next end step, you may play those cards. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUESTING_DRUID_SEEK_THE_BEAST,
        "Questing Druid",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .color(Color::White)
                    .color(Color::Blue)
                    .color(Color::Black)
                    .color(Color::Red),
            ),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever you cast a spell that's white, blue, black, or red, put a +1/+1 counter on this creature."),
    )
    .with_adventure(
        CardDefinition::instant(QUESTING_DRUID_SEEK_THE_BEAST, "Seek the Beast", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], may_play_top(2, None, PlayUntil::YourNextEndStep)),
    )
}
