use crate::helpers::*;
use crate::ids::WHITE_SUNS_TWILIGHT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// White Sun's Twilight: You gain X life. Create X 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and "This token can't block." If X is 5 or more, destroy all other creatures. (Players dealt combat damage by a creature with toxic 1 also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHITE_SUNS_TWILIGHT, "White Sun's Twilight", "{X}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("one", token_ids::PHYREXIAN_MITE),
                Amount::X,
            )
            .named("created"),
            // "Other": the Mites just made aren't destroyed.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 5,
                },
                Effect::Destroy(Objects::Matching(
                    mtg_engine_core::target::ObjectFilter::creature()
                        .other_than(Objects::named("created")),
                )),
            ),
        ]),
    )
}
