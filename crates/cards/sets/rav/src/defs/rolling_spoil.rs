use crate::helpers::*;
use crate::ids::ROLLING_SPOIL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rolling Spoil: Destroy target land. If {B} was spent to cast this spell, all creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROLLING_SPOIL, "Rolling Spoil", "{2}{G}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                spent(ManaType::Black),
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            ),
        ]),
    )
}
