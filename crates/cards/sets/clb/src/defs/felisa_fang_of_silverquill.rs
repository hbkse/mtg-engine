use crate::helpers::*;
use crate::ids::FELISA_FANG_OF_SILVERQUILL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Felisa, Fang of Silverquill: Flying
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// Whenever a nontoken creature you control dies, if it had counters on it, create X tapped 2/1 white and black Inkling creature tokens with flying, where X is the number of counters it had on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELISA_FANG_OF_SILVERQUILL,
        "Felisa, Fang of Silverquill",
        "{2}{W}{B}",
        &["Vampire", "Wizard"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::mentor())
    // Rules 603.4 / 603.10a: the creature as it last existed.
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(creatures_you_control().token(false)),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_any_counter(),
            },
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("clb", token_ids::INKLING_2_1_WHITE_BLACK),
                Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::TotalCounters,
                },
            )
            .tokens_tapped(),
        )
        .with_text("Whenever a nontoken creature you control dies, if it had counters on it, create X tapped 2/1 white and black Inkling creature tokens with flying, where X is the number of counters it had on it."),
    )
}
