use crate::helpers::*;
use crate::ids::RED_HERRING;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Red Herring: Haste
// This creature attacks each combat if able.
// {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RED_HERRING,
        "Red Herring",
        "{1}{R}",
        &["Clue", "Fish"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this creature: Draw a card."),
    )
}
