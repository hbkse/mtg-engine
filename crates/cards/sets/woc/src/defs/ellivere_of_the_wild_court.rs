use crate::helpers::*;
use crate::ids::ELLIVERE_OF_THE_WILD_COURT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ellivere of the Wild Court: Whenever Ellivere enters or attacks, create a Virtuous Role token attached to another target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1 for each enchantment you control.)
// Whenever an enchanted creature you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELLIVERE_OF_THE_WILD_COURT,
        "Ellivere of the Wild Court",
        "{2}{G}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::create_tokens(token("woc", token_ids::VIRTUOUS), 1)
                .attached_to(Objects::Target(0)),
        )
        .with_text("Whenever Ellivere enters or attacks, create a Virtuous Role token attached to another target creature you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().enchanted(true),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an enchanted creature you control deals combat damage to a player, draw a card."),
    )
}
