use crate::helpers::*;
use crate::ids::OIL_GORGER_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Oil-Gorger Troll: When this creature enters, you gain 3 life. Then if you control a permanent with an oil counter on it, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OIL_GORGER_TROLL,
        "Oil-Gorger Troll",
        "{3}{G}{G}",
        &["Phyrexian", "Troll", "Warrior"],
        3,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::gain_life(3),
            Effect::when(
                you_control_one(ObjectFilter::permanent().with_counter(oil())),
                Effect::draw(1),
            ),
        ]))
        .with_text("When this creature enters, you gain 3 life. Then if you control a permanent with an oil counter on it, draw a card."),
    )
}
