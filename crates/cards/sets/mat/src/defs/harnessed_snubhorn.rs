use crate::ids::HARNESSED_SNUBHORN;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Harnessed Snubhorn: Vigilance
// Whenever this creature deals combat damage to a player, return target artifact or enchantment card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARNESSED_SNUBHORN,
        "Harnessed Snubhorn",
        "{3}{W}",
        &["Dinosaur"],
        2,
        5,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, return target artifact or enchantment card from your graveyard to the battlefield."),
    )
}
