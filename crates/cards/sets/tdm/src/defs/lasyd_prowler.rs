use crate::helpers::*;
use crate::ids::LASYD_PROWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lasyd Prowler: When this creature enters, you may mill cards equal to the number of lands you control.
// Renew — {1}{G}, Exile this card from your graveyard: Put X +1/+1 counters on target creature, where X is the number of land cards in your graveyard. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LASYD_PROWLER,
        "Lasyd Prowler",
        "{2}{G}{G}",
        &["Snake", "Ranger"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Mill {
                player: PlayerRef::Controller,
                count: count(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
            }),
        })
        .with_text("When this creature enters, you may mill cards equal to the number of lands you control."),
    )
    .with_ability(renew(
        "{1}{G}",
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: count(ObjectFilter::card_in_graveyard().you_control().with_type(CardType::Land)),
        },
        "Renew — {1}{G}, Exile this card from your graveyard: Put X +1/+1 counters on target creature, where X is the number of land cards in your graveyard. Activate only as a sorcery.",
    ))
}
