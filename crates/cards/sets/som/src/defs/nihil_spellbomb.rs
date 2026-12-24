use crate::helpers::*;
use crate::ids::NIHIL_SPELLBOMB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nihil Spellbomb: {T}, Sacrifice this artifact: Exile target player's graveyard.
// When this artifact is put into a graveyard from the battlefield, you may pay {B}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NIHIL_SPELLBOMB, "Nihil Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
                )),
            )
            .with_text("{T}, Sacrifice this artifact: Exile target player's graveyard."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, you may pay {B}. If you do, draw a card."),
        )
}
