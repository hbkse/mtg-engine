use crate::helpers::*;
use crate::ids::PANIC_SPELLBOMB;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Panic Spellbomb: {T}, Sacrifice this artifact: Target creature can't block this turn.
// When this artifact is put into a graveyard from the battlefield, you may pay {R}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PANIC_SPELLBOMB, "Panic Spellbomb", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("{T}, Sacrifice this artifact: Target creature can't block this turn."),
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
                        mana: cost("{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, you may pay {R}. If you do, draw a card."),
        )
}
