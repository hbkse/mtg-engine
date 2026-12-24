use crate::helpers::*;
use crate::ids::HOARD_HAULER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hoard Hauler: Trample
// Whenever this Vehicle deals combat damage to a player, create a Treasure token for each artifact they control.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HOARD_HAULER, "Hoard Hauler", "{3}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("snc", token_ids::TREASURE),
                    count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .triggering_player_controls(),
                    ),
                ),
            )
            .with_text("Whenever this Vehicle deals combat damage to a player, create a Treasure token for each artifact they control."),
        )
        .with_ability(Ability::crew(3))
}
