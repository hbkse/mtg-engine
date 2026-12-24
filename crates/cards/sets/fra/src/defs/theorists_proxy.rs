use crate::helpers::*;
use crate::ids::THEORISTS_PROXY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Theorist's Proxy: Flash When this creature enters, empower Jace 3. (Put three loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.") {U}, Sacrifice this creature: The next spell you cast this turn can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THEORISTS_PROXY,
        "Theorist's Proxy",
        "{1}{U}",
        &["Illusion"],
        0,
        3,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::empower_jace(3))
            .with_text("When this creature enters, empower Jace 3."),
    )
    .with_ability(
        // Rule 611.2f.
        Ability::activated(
            vec![mana("{U}"), Cost::SacrificeThis],
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell(),
                ability: Box::new(Ability::Static(StaticAbility::cant_be_countered(
                    ObjectFilter::spell().this(),
                ))),
            },
        )
        .with_text(
            "{U}, Sacrifice this creature: The next spell you cast this turn can't be countered.",
        ),
    )
}
