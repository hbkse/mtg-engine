use crate::ids::CHANGE_OF_PLANS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Change of Plans: Each of X target creatures you control connive. You may have any number of them phase out. (To have a creature connive, draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature. Treat phased-out permanents and anything attached to them as though they don't exist until their controller's next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANGE_OF_PLANS, "Change of Plans", "{X}{1}{U}").spell(
        vec![TargetSpec::creature().you_control().exactly(Amount::X)],
        Effect::seq(vec![
            // Rule 701.50c: one at a time.
            Effect::connive_objects(Objects::EachTarget),
            // Chosen after all of them have connived.
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent().among(Objects::EachTarget),
            )
            .named("chosen"),
            Effect::PhaseOut {
                what: Objects::named("chosen"),
                cant_phase_in: None,
            },
        ]),
    )
}
