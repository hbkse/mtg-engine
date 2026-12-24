use crate::helpers::*;
use crate::ids::ORCRIST_GOBLIN_CLEAVER;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Orcrist, Goblin-cleaver: Equipped creature gets +2/+2 and has trample.
// Whenever equipped creature deals combat damage to a player, choose a creature type. Create a Treasure token for each creature you control of that type.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORCRIST_GOBLIN_CLEAVER, "Orcrist, Goblin-cleaver", "{3}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    // The chosen type is this Equipment's (rule 608.2d).
                    Effect::ChooseCreatureType,
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("hob", token_ids::TREASURE)),
                        count: count(creatures_you_control().chosen_type()),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    },
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, choose a creature type. Create a Treasure token for each creature you control of that type."),
        )
        .with_ability(Ability::equip("{3}"))
}
