use crate::helpers::*;
use crate::ids::YOSHIMARU_EVER_FAITHFUL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Yoshimaru, Ever Faithful: Whenever another legendary permanent you control enters, put a +1/+1 counter on Yoshimaru.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(YOSHIMARU_EVER_FAITHFUL,
        "Yoshimaru, Ever Faithful", "{W}", &["Dog"], 1, 1)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .supertype(Supertype::Legendary)
                    .you_control()
                    .other(),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another legendary permanent you control enters, put a +1/+1 counter on Yoshimaru."),
    )
    .with_keywords(&[Keyword::Partner])
}
