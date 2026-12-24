use crate::helpers::*;
use crate::ids::HORIZON_SPELLBOMB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Horizon Spellbomb: {2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// When this artifact is put into a graveyard from the battlefield, you may pay {G}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HORIZON_SPELLBOMB, "Horizon Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                search_basic_lands(1, CardDestination::Hand),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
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
                        mana: cost("{G}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, you may pay {G}. If you do, draw a card."),
        )
}
