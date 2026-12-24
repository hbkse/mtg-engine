use crate::helpers::*;
use crate::ids::RAYBLADE_TROOPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rayblade Trooper: When this creature enters, put a +1/+1 counter on target creature you control.
// Whenever a nontoken creature you control with a +1/+1 counter on it dies, create a 1/1 white Human Soldier creature token.
// Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAYBLADE_TROOPER,
        "Rayblade Trooper",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .you_control()
                    .token(false)
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever a nontoken creature you control with a +1/+1 counter on it dies, create a 1/1 white Human Soldier creature token."),
    )
    .with_ability(Ability::warp("{1}{W}"))
}
