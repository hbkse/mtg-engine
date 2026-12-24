use crate::ids::VIRIDIAN_REVEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Viridian Revel: Whenever an artifact is put into an opponent's graveyard from the battlefield, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VIRIDIAN_REVEL, "Viridian Revel", "{1}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .owned_by(ControllerFilter::Opponent),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever an artifact is put into an opponent's graveyard from the battlefield, you may draw a card."),
    )
}
