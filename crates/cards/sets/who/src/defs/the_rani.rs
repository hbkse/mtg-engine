use crate::helpers::*;
use crate::ids::THE_RANI;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Rani: Whenever The Rani enters or attacks, create a red Aura enchantment token named Mark of the Rani attached to another target creature. That token has enchant creature and "Enchanted creature gets +2/+2 and is goaded."
// Whenever a goaded creature deals combat damage to one of your opponents, investigate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_RANI, "The Rani", "{1}{U}{B}{R}", &["Time Lord", "Scientist"], 3, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::create_tokens(token("who", token_ids::MARK_OF_THE_RANI), 1)
                    .attached_to(Objects::Target(0)),
            )
            .with_text("Whenever The Rani enters or attacks, create a red Aura enchantment token named Mark of the Rani attached to another target creature. That token has enchant creature and \"Enchanted creature gets +2/+2 and is goaded.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::creature().goaded(true),
                    Some(true),
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::investigate(),
            )
            .with_text("Whenever a goaded creature deals combat damage to one of your opponents, investigate."),
        )
}
