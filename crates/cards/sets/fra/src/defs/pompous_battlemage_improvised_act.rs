use crate::ids::POMPOUS_BATTLEMAGE_IMPROVISED_ACT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Pompous Battlemage: Prowess. This creature enters prepared.
// // Improvised Act: You may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POMPOUS_BATTLEMAGE_IMPROVISED_ACT,
        "Pompous Battlemage",
        "{R}",
        &["Goblin", "Sorcerer"],
        1,
        1,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(POMPOUS_BATTLEMAGE_IMPROVISED_ACT, "Improvised Act", "{R}").spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        ),
    )
}
