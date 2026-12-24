use crate::ids::BEAST_WHISPERER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Beast Whisperer: Whenever you cast a creature spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEAST_WHISPERER,
        "Beast Whisperer",
        "{2}{G}{G}",
        &["Elf", "Druid"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a creature spell, draw a card."),
    )
}
