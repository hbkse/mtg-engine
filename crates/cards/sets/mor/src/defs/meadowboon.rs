use crate::helpers::*;
use crate::ids::MEADOWBOON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Meadowboon: When this creature leaves the battlefield, put a +1/+1 counter on each creature target player controls.
// Evoke {3}{W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEADOWBOON, "Meadowboon", "{2}{W}{W}", &["Elemental"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![TargetSpec::player()],
                plus_one_counter(Objects::Matching(
                    ObjectFilter::creature().controlled_by_target(0),
                )),
            )
            .with_text("When this creature leaves the battlefield, put a +1/+1 counter on each creature target player controls."),
        )
        .evoke("{3}{W}")
}
