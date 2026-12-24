use crate::ids::BLOODBOND_MARCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodbond March: Whenever a player casts a creature spell, each player returns all cards with the same name as that spell from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOODBOND_MARCH, "Bloodbond March", "{2}{B}{G}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            // Rule 608.2c: each player puts their own.
Effect::performed_by(PlayerRef::EachPlayer, Effect::PutOntoBattlefield {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().same_name_as(Objects::Triggering)),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            }),
        )
        .with_text("Whenever a player casts a creature spell, each player returns all cards with the same name as that spell from their graveyard to the battlefield."),
    )
}
