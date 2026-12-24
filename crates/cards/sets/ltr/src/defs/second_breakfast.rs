use crate::helpers::*;
use crate::ids::SECOND_BREAKFAST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Second Breakfast: Up to two target creatures each get +2/+1 until end of turn. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SECOND_BREAKFAST, "Second Breakfast", "{2}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::pump(Objects::EachTarget, 2, 1),
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        ]),
    )
}
