use crate::ids::INCREASING_SAVAGERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Increasing Savagery: Put five +1/+1 counters on target creature. If this spell was cast from a graveyard, put ten +1/+1 counters on that creature instead.
// Flashback {5}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCREASING_SAVAGERY, "Increasing Savagery", "{2}{G}{G}")
        .with_ability(Ability::flashback("{5}{G}{G}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::IfElse {
                    condition: Box::new(Condition::CastFromGraveyard),
                    then: Box::new(Amount::Fixed(10)),
                    otherwise: Box::new(Amount::Fixed(5)),
                },
            },
        )
}
