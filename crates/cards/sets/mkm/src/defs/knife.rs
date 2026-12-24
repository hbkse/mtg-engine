use crate::helpers::*;
use crate::ids::KNIFE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::FirstStrike, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Knife: During your turn, equipped creature gets +1/+0 and has first strike.
// {2}, Sacrifice this Equipment: Draw a card.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KNIFE, "Knife", "{R}")
        .with_subtypes(&["Clue", "Equipment"])
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(FirstStrike)),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, Sacrifice this Equipment: Draw a card."),
        )
        .with_ability(Ability::equip("{2}"))
}
