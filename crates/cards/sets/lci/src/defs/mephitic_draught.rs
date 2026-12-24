use crate::helpers::*;
use crate::ids::MEPHITIC_DRAUGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mephitic Draught: When this artifact enters or is put into a graveyard from the battlefield, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MEPHITIC_DRAUGHT, "Mephitic Draught", "{1}{B}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
            ]),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("When this artifact enters or is put into a graveyard from the battlefield, you draw a card and you lose 1 life."),
    )
}
