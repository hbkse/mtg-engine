use crate::ids::KITHKIN_MOURNCALLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Kithkin Mourncaller: Whenever an attacking Kithkin or Elf is put into your graveyard from the battlefield, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITHKIN_MOURNCALLER,
        "Kithkin Mourncaller",
        "{2}{G}",
        &["Kithkin", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            // Judged as it last existed (603.10a); "your graveyard" is its owner's.
            Trigger::dies(
                ObjectFilter::permanent()
                    .attacking()
                    .subtype("Kithkin")
                    .subtype("Elf")
                    .you_own(),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever an attacking Kithkin or Elf is put into your graveyard from the battlefield, you may draw a card."),
    )
}
