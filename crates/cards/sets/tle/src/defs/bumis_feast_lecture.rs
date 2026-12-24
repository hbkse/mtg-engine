use crate::helpers::*;
use crate::ids::BUMIS_FEAST_LECTURE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Bumi's Feast Lecture: Create a Food token. Then earthbend X, where X is twice the number of Foods you control. (A Food token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life." To earthbend X, target land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BUMIS_FEAST_LECTURE, "Bumi's Feast Lecture", "{1}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![land_you_control()],
            Effect::seq(vec![
                Effect::create_tokens(token("tla", token_ids::FOOD), 1),
                Effect::earthbend_by(
                    0,
                    Amount::Scaled(
                        Box::new(count(
                            ObjectFilter::permanent().subtype("Food").you_control(),
                        )),
                        2,
                    ),
                ),
            ]),
        )
}
