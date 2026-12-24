use crate::helpers::*;
use crate::ids::JADE_ORB_OF_DRAGONKIND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRider, ManaType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Jade Orb of Dragonkind: {T}: Add {G}. When you spend this mana to cast a Dragon creature spell, it enters with an additional +1/+1 counter on it and gains hexproof until your next turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JADE_ORB_OF_DRAGONKIND, "Jade Orb of Dragonkind", "{2}{G}")
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Green]),
            restriction: None,
            rider: Some(ManaRider::WhenSpent {
                on_ability: None,
                spells: ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .subtype("Dragon"),
                // Rule 400.7a: what the spell gains, the permanent has.
                effect: Box::new(Effect::seq(vec![
                    Effect::EntersWithCounters {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                    Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                        Objects::Triggering,
                        Keyword::Hexproof,
                    ))),
                ])),
                this_turn: false,
            }),
            persistent: false,
        }))
}
