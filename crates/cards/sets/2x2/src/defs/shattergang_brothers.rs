use crate::helpers::*;
use crate::ids::SHATTERGANG_BROTHERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shattergang Brothers: {2}{B}, Sacrifice a creature: Each other player sacrifices a creature.
// {2}{R}, Sacrifice an artifact: Each other player sacrifices an artifact.
// {2}{G}, Sacrifice an enchantment: Each other player sacrifices an enchantment.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    let enchantment = || ObjectFilter::permanent().with_type(CardType::Enchantment);
    CardDefinition::creature(
        SHATTERGANG_BROTHERS,
        "Shattergang Brothers",
        "{1}{B}{R}{G}",
        &["Goblin", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("{2}{B}, Sacrifice a creature: Each other player sacrifices a creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::SacrificeMatching(artifact().you_control()),
            ],
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: artifact(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("{2}{R}, Sacrifice an artifact: Each other player sacrifices an artifact."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{G}"),
                Cost::SacrificeMatching(enchantment().you_control()),
            ],
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: enchantment(),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "{2}{G}, Sacrifice an enchantment: Each other player sacrifices an enchantment.",
        ),
    )
}
