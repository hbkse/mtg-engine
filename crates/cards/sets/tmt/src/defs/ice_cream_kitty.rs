use crate::helpers::*;
use crate::ids::ICE_CREAM_KITTY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ice Cream Kitty: {2}, Sacrifice another creature or token: Draw a card. Activate only as a sorcery.
// {2}, {T}, Sacrifice this creature: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICE_CREAM_KITTY,
        "Ice Cream Kitty",
        "{1}{B/G}",
        &["Food", "Cat", "Mutant"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().other().any_of(
                    vec![
                        ObjectFilter::creature(),
                        ObjectFilter::permanent().token(true),
                    ],
                )),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "{2}, Sacrifice another creature or token: Draw a card. Activate only as a sorcery.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("{2}, {T}, Sacrifice this creature: You gain 3 life."),
    )
}
