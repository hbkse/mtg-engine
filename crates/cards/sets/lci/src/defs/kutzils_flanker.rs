use crate::ids::KUTZILS_FLANKER;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kutzil's Flanker: Flash
// When this creature enters, choose one —
// • Put a +1/+1 counter on this creature for each creature that left the battlefield under your control this turn.
// • You gain 2 life and scry 2.
// • Exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUTZILS_FLANKER,
        "Kutzil's Flanker",
        "{2}{W}",
        &["Cat", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        // Rule 700.1: each creature that left, any way.
                        count: Amount::count_this_turn(EventFilter::leaves_battlefield(
                            ObjectFilter::creature().you_control(),
                        )),
                    },
                ),
                (
                    vec![],
                    Effect::seq(vec![Effect::gain_life(2), Effect::scry(2)]),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    )),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
