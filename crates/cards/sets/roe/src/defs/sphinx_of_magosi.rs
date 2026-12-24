use crate::helpers::*;
use crate::ids::SPHINX_OF_MAGOSI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sphinx of Magosi: Flying
// {2}{U}: Draw a card, then put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_MAGOSI,
        "Sphinx of Magosi",
        "{3}{U}{U}{U}",
        &["Sphinx"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::plus_one_counters_on_self(1)]),
        )
        .with_text("{2}{U}: Draw a card, then put a +1/+1 counter on this creature."),
    )
}
