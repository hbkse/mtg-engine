use crate::helpers::*;
use crate::ids::SCROLL_OF_AVACYN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scroll of Avacyn: {1}, Sacrifice this artifact: Draw a card. If you control an Angel, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCROLL_OF_AVACYN, "Scroll of Avacyn", "{1}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Angel")),
                    Effect::gain_life(5),
                ),
            ]),
        )
        .with_text(
            "{1}, Sacrifice this artifact: Draw a card. If you control an Angel, you gain 5 life.",
        ),
    )
}
