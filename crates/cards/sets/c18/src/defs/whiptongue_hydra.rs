use crate::helpers::*;
use crate::ids::WHIPTONGUE_HYDRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Whiptongue Hydra: Reach
// When this creature enters, destroy all creatures with flying. Put a +1/+1 counter on this creature for each creature destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHIPTONGUE_HYDRA, "Whiptongue Hydra", "{5}{G}", &["Lizard", "Hydra"], 4, 4)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::creature().with_keyword(Keyword::Flying),
                    ))
                    .named("destroyed"),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::named("destroyed"),
                    },
                ]),
            )
            .with_text("When this creature enters, destroy all creatures with flying. Put a +1/+1 counter on this creature for each creature destroyed this way."),
        )
}
