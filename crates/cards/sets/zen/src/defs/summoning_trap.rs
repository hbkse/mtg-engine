use crate::helpers::*;
use crate::ids::SUMMONING_TRAP;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Summoning Trap: If a creature spell you cast this turn was countered by a spell or ability an opponent controlled, you may pay {0} rather than pay this spell's mana cost.
// Look at the top seven cards of your library. You may put a creature card from among them onto the battlefield. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUMMONING_TRAP, "Summoning Trap", "{4}{G}{G}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::happened_this_turn(
                EventFilter::new(EventKind::SpellCountered)
                    .object(
                        ObjectFilter::spell()
                            .with_type(CardType::Creature)
                            .cast_by(ControllerFilter::You),
                    )
                    .by(Who::Opponent),
            )),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
}
