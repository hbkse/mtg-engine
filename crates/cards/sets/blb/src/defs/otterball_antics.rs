use crate::helpers::*;
use crate::ids::OTTERBALL_ANTICS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Otterball Antics: Create a 1/1 blue and red Otter creature token with prowess. If this spell was cast from anywhere other than your hand, put a +1/+1 counter on that creature. (Whenever you cast a noncreature spell, a creature with prowess gets +1/+1 until end of turn.)
// Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OTTERBALL_ANTICS, "Otterball Antics", "{1}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("blb", token_ids::OTTER), 1).named("created"),
                Effect::when(
                    // A copy wasn't cast at all (707.10), so it isn't
                    // "cast from anywhere other than your hand".
                    Condition::All(vec![
                        Condition::WasCast,
                        Condition::Not(Box::new(Condition::CastFromHand)),
                    ]),
                    plus_one_counter(Objects::named("created")),
                ),
            ]),
        )
        .with_ability(Ability::flashback("{3}{U}"))
}
