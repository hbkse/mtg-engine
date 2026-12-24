use crate::helpers::*;
use crate::ids::SPLIT_THE_PARTY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Split the Party: Choose target player. Return half the creatures they control to their owner's hand, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLIT_THE_PARTY, "Split the Party", "{3}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rule 107.1a: rounded up; you choose which.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature().controlled_by_target(0),
                count: Amount::Half {
                    of: Box::new(count(ObjectFilter::creature().controlled_by_target(0))),
                    round_up: true,
                },
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    )
}
