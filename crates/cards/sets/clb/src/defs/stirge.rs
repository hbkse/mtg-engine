use crate::helpers::*;
use crate::ids::STIRGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Stirge: Flying
// This creature can't block.
// Blood Drain — {1}{B}, Pay 1 life, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STIRGE, "Stirge", "{B}", &["Insect", "Bat"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::PayLife(1), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("Blood Drain — {1}{B}, Pay 1 life, Sacrifice this creature: Draw a card."),
        )
}
