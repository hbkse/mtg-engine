use crate::helpers::*;
use crate::ids::ALSEID_OF_LIFES_BOUNTY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Alseid of Life's Bounty: Lifelink
// {1}, Sacrifice this creature: Target creature or enchantment you control gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALSEID_OF_LIFES_BOUNTY,
        "Alseid of Life's Bounty",
        "{W}",
        &["Nymph"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Enchantment])
                    .you_control(),
            )],
            // "The color of your choice": one of the five.
            Effect::ChoiceOf(
                [Color::White, Color::Blue, Color::Black, Color::Red, Color::Green]
                    .into_iter()
                    .map(|color| {
                        Effect::gain_ability(
                            Objects::Target(0),
                            Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(color)),
                        )
                    })
                    .collect(),
            ),
        )
        .with_text("{1}, Sacrifice this creature: Target creature or enchantment you control gains protection from the color of your choice until end of turn."),
    )
}
