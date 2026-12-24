use crate::ids::GIVE_TAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Give // Take
// Give ({2}{G}, Sorcery): Put three +1/+1 counters on target creature.
// Take ({2}{U}, Sorcery): Remove all +1/+1 counters from target creature you control. Draw that many cards.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = GIVE_TAKE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Give", "{2}{G}").spell(
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(3),
            },
        ),
        CardDefinition::sorcery(id, "Take", "{2}{U}")
            .spell(
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::RemoveCounters {
                        from: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                        },
                    }
                    .named("counters"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("counters"),
                    },
                ]),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
