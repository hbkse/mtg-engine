use crate::helpers::*;
use crate::ids::ORIGIN_SPELLBOMB;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Origin Spellbomb: {1}, {T}, Sacrifice this artifact: Create a 1/1 colorless Myr artifact creature token.
// When this artifact is put into a graveyard from the battlefield, you may pay {W}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORIGIN_SPELLBOMB, "Origin Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("som", token_ids::MYR_1_1_COLORLESS), 1),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Create a 1/1 colorless Myr artifact creature token."),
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
                        mana: cost("{W}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, you may pay {W}. If you do, draw a card."),
        )
}
