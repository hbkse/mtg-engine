use crate::helpers::*;
use crate::ids::WEFTBLADE_ENHANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Weftblade Enhancer: When this creature enters, put a +1/+1 counter on each of up to two target creatures.
// Warp {2}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEFTBLADE_ENHANCER,
        "Weftblade Enhancer",
        "{5}{W}",
        &["Drix", "Artificer"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on each of up to two target creatures.",
        ),
    )
    .with_ability(Ability::warp("{2}{W}"))
}
