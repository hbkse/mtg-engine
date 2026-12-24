use crate::helpers::*;
use crate::ids::CO_OPTION_ADJUTANT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Co-Option Adjutant: Artifact creatures you control have "Whenever this creature deals combat damage to a player, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CO_OPTION_ADJUTANT,
        "Co-Option Adjutant",
        "{3}{U}",
        &["Borg"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals combat damage to a player, draw a card."),
        ),
    }))
}
