use crate::ids::BENNIE_BRACKS_ZOOLOGIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Bennie Bracks, Zoologist: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// At the beginning of each end step, if you created a token this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENNIE_BRACKS_ZOOLOGIST,
        "Bennie Bracks, Zoologist",
        "{3}{W}",
        &["Elf", "Druid"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            // Rules 111.1 / 111.2: a token enters only by being created, and
            // the player who creates it is its owner.
            Condition::happened_this_turn(
                EventFilter::new(EventKind::Entered)
                    .object(ObjectFilter::permanent().you_own().token(true)),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "At the beginning of each end step, if you created a token this turn, draw a card.",
        ),
    )
}
