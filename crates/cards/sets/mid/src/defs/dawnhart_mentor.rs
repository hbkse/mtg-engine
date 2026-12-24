use crate::helpers::*;
use crate::ids::DAWNHART_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dawnhart Mentor: When this creature enters, create a 1/1 white Human creature token.
// Coven — {5}{G}: Target creature you control gets +3/+3 and gains trample until end of turn. Activate only if you control three or more creatures with different powers.
pub fn card() -> CardDefinition {
    let coven = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::DistinctPowers,
        },
        n: 3,
    };
    CardDefinition::creature(DAWNHART_MENTOR, "Dawnhart Mentor", "{2}{G}", &["Human", "Warlock"], 0, 4)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("mid", token_ids::HUMAN_1_1_WHITE),
                1,
            ))
            .with_text("When this creature enters, create a 1/1 white Human creature token."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(coven()),
                ..ActivatedAbility::new(
                    vec![mana("{5}{G}")],
                    vec![TargetSpec::creature().you_control()],
                    Effect::seq(vec![
                        Effect::pump(0, 3, 3),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    ]),
                )
            })
            .with_text("Coven — {5}{G}: Target creature you control gets +3/+3 and gains trample until end of turn. Activate only if you control three or more creatures with different powers."),
        )
}
