use crate::ids::WAND_OF_THE_ELEMENTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wand of the Elements: {T}, Sacrifice an Island: Create a 2/2 blue Elemental creature token with flying.
// {T}, Sacrifice a Mountain: Create a 3/3 red Elemental creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAND_OF_THE_ELEMENTS, "Wand of the Elements", "{4}")
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Island").you_control(),
                    ),
                ],
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token(
                        "Elemental",
                        &[Color::Blue],
                        &["Elemental"],
                        2,
                        2,
                    )
                    .with_keywords(&[Keyword::Flying]),
                    1,
                ),
            )
            .with_text(
                "{T}, Sacrifice an Island: Create a 2/2 blue Elemental creature token with flying.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Mountain").you_control(),
                    ),
                ],
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token(
                        "Elemental",
                        &[Color::Red],
                        &["Elemental"],
                        3,
                        3,
                    ),
                    1,
                ),
            )
            .with_text("{T}, Sacrifice a Mountain: Create a 3/3 red Elemental creature token."),
        )
}
