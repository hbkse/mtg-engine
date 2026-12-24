use crate::ids::BATTLEFIELD_SCAVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// You may exert this creature as it attacks. (It won't untap during your next untap step.)
// Whenever you exert a creature, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEFIELD_SCAVENGER,
        "Battlefield Scavenger",
        "{1}{R}",
        &["Jackal", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::exert_as_it_attacks())
    .with_ability(
        Ability::triggered(
            Trigger::exerts(Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever you exert a creature, you may discard a card. If you do, draw a card.",
        ),
    )
}
