use crate::ids::BELLO_BARD_OF_THE_BRAMBLES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Bello, Bard of the Brambles: During your turn, each non-Equipment artifact and non-Aura enchantment you control with mana value 4 or greater is a 4/4 Elemental creature in addition to its other types and has indestructible, haste, and "Whenever this creature deals combat damage to a player, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLO_BARD_OF_THE_BRAMBLES,
        "Bello, Bard of the Brambles",
        "{1}{R}{G}",
        &["Raccoon", "Bard"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .you_control()
                .min_mana_value(4)
                .any_of(vec![
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .not_subtype("Equipment"),
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .not_subtype("Aura"),
                ]),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                add_subtypes: vec!["Elemental".into()],
                set_base_pt: Some((4, 4)),
                add_abilities: vec![
                    Ability::Keyword(Keyword::Indestructible),
                    Ability::Keyword(Keyword::Haste),
                    Ability::triggered(
                        Trigger::this_deals_combat_damage_to_player(),
                        vec![],
                        Effect::draw(1),
                    )
                    .with_text(
                        "Whenever this creature deals combat damage to a player, draw a card.",
                    ),
                ],
                ..Default::default()
            },
        },
    ))
}
