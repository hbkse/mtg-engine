use crate::helpers::*;
use crate::ids::FLIGHT_SPELLBOMB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flight Spellbomb: {T}, Sacrifice this artifact: Target creature gains flying until end of turn.
// When this artifact is put into a graveyard from the battlefield, you may pay {U}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLIGHT_SPELLBOMB, "Flight Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text("{T}, Sacrifice this artifact: Target creature gains flying until end of turn."),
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
                        mana: cost("{U}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, you may pay {U}. If you do, draw a card."),
        )
}
