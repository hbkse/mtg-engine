use crate::helpers::*;
use crate::ids::AYARA_FIRST_OF_LOCTHWAIN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ayara, First of Locthwain: Whenever Ayara or another black creature you control enters, each opponent loses 1 life and you gain 1 life.
// {T}, Sacrifice another black creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AYARA_FIRST_OF_LOCTHWAIN,
        "Ayara, First of Locthwain",
        "{B}{B}{B}",
        &["Elf", "Noble"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // "Ayara or another black creature": the qualifier applies only to
            // the other creatures.
            Trigger::enters(ObjectFilter::creature().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature()
                    .color(Color::Black)
                    .you_control()
                    .other(),
            ])),
            vec![],
            drain(1),
        )
        .with_text("Whenever Ayara or another black creature you control enters, each opponent loses 1 life and you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::creature()
                        .color(Color::Black)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Sacrifice another black creature: Draw a card."),
    )
}
