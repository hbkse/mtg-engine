use crate::ids::NARSET_JESKAI_WAYMASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Narset, Jeskai Waymaster: At the beginning of your end step, you may discard your hand. If you do, draw cards equal to the number of spells you've cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NARSET_JESKAI_WAYMASTER,
        "Narset, Jeskai Waymaster",
        "{U}{R}{W}",
        &["Human", "Monk"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::spells_cast_this_turn(ObjectFilter::spell()),
                    },
                ])),
            },
        )
        .with_text("At the beginning of your end step, you may discard your hand. If you do, draw cards equal to the number of spells you've cast this turn."),
    )
}
