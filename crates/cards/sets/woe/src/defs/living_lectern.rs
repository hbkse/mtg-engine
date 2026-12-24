use crate::helpers::*;
use crate::ids::LIVING_LECTERN;
use crate::token_ids::SORCERER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Living Lectern: {1}, Sacrifice this creature: Draw a card. Create a Sorcerer Role token attached to up to one other target creature you control. Activate only as a sorcery. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1 and has "Whenever this creature attacks, scry 1.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_LECTERN,
        "Living Lectern",
        "{1}{U}",
        &["Construct"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().you_control().other()).optional()],
            Effect::seq(vec![
                Effect::draw(1),
                create_role(SORCERER, Objects::Target(0)),
            ]),
        )
        .with_text("{1}, Sacrifice this creature: Draw a card. Create a Sorcerer Role token attached to up to one other target creature you control. Activate only as a sorcery."),
    )
}
