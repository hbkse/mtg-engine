use crate::helpers::*;
use crate::ids::ANTIQUITIES_ON_THE_LOOSE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Antiquities on the Loose: Create two 2/2 red and white Spirit creature tokens. Then if this spell was cast from anywhere other than your hand, put a +1/+1 counter on each Spirit you control.
// Flashback {4}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        ANTIQUITIES_ON_THE_LOOSE,
        "Antiquities on the Loose",
        "{1}{W}{W}",
    )
    .with_ability(Ability::flashback("{4}{W}{W}"))
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("sos", token_ids::SPIRIT_2_2_WHITE_RED), 2),
            Effect::when(
                Condition::All(vec![
                    Condition::WasCast,
                    Condition::Not(Box::new(Condition::CastFromHand)),
                ]),
                plus_one_counter_on(Objects::Matching(
                    ObjectFilter::permanent().subtype("Spirit").you_control(),
                )),
            ),
        ]),
    )
}
