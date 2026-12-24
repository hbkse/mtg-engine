use crate::helpers::*;
use crate::ids::MARTIAL_COUP;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Martial Coup: Create X 1/1 white Soldier creature tokens. If X is 5 or more, destroy all other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARTIAL_COUP, "Martial Coup", "{X}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("con", token_ids::SOLDIER_1_1_WHITE),
                Amount::X,
            )
            .named("created"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 5,
                },
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().other_than(Objects::named("created")),
                )),
            ),
        ]),
    )
}
