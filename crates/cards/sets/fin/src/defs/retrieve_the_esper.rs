use crate::helpers::*;
use crate::ids::RETRIEVE_THE_ESPER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Retrieve the Esper: Create a 3/3 blue Robot Warrior artifact creature token. Then if this spell was cast from a graveyard, put two +1/+1 counters on that token.
// Flashback {5}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETRIEVE_THE_ESPER, "Retrieve the Esper", "{3}{U}")
        .with_ability(Ability::flashback("{5}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("fin", token_ids::ROBOT_WARRIOR), 1).named("created"),
                Effect::when(
                    Condition::CastFromGraveyard,
                    Effect::PutCounters {
                        on: Objects::named("created"),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(2),
                    },
                ),
            ]),
        )
}
