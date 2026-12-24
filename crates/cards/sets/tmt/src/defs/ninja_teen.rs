use crate::helpers::*;
use crate::ids::NINJA_TEEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Ninja Teen: (Gain the next level as a sorcery to add its ability.)
// Whenever a creature you control leaves the battlefield, each opponent loses 1 life.
// {1}{B}: Level 2
// Creatures you control get +1/+0 and have menace.
// {B}: Level 3
// Creature cards in your graveyard have sneak {3}{B}.
// You may cast creature spells from your graveyard using their sneak abilities.
pub fn card() -> CardDefinition {
    CardDefinition::class(NINJA_TEEN, "Ninja Teen", "{2}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(creatures_you_control()),
                vec![],
                lose(1, PlayerRef::EachOpponent),
            )
            .with_text(
                "Whenever a creature you control leaves the battlefield, each opponent loses 1 life.",
            ),
        )
        .class_level(
            2,
            "{1}{B}",
            vec![
                Ability::anthem(creatures_you_control(), 1, 0),
                Ability::grant(creatures_you_control(), Keyword::Menace),
            ],
        )
        .class_level(
            3,
            "{B}",
            vec![
                Ability::Static(StaticAbility::GrantAbility {
                    filter: creature_card_in_your_graveyard(),
                    ability: Box::new(Ability::sneak("{3}{B}")),
                }),
                Ability::Static(StaticAbility::GrantAbility {
                    filter: creature_card_in_your_graveyard(),
                    ability: Box::new(Ability::CastFromGraveyardUsing(AlternativeCost::Sneak)),
                }),
            ],
        )
}
