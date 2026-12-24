use crate::helpers::*;
use crate::ids::MIMEOPLASM_REVERED_ONE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mimeoplasm, Revered One: As Mimeoplasm enters, exile up to X creature cards from your graveyard. It enters with three +1/+1 counters on it for each creature card exiled this way.
// {2}: Mimeoplasm becomes a copy of target creature card exiled with it, except it's 0/0 and has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIMEOPLASM_REVERED_ONE,
        "Mimeoplasm, Revered One",
        "{X}{B}{G}{U}",
        &["Ooze"],
        0,
        0,
    )
    .legendary()
    // Rules 614.13, 107.3m (the spell's X), 614.1c / 122.6a (the counters
    // come with it as it enters); the cards are exiled with it (607.2a).
    .with_ability(Ability::as_enters_exile_up_to(
        creature_card_in_your_graveyard(),
        Amount::X,
        Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Scaled(
                Box::new(Amount::Aggregate {
                    over: Objects::named("exiled"),
                    what: Aggregate::Count,
                }),
                3,
            ),
        },
    ))
    .with_ability(
        // Rules 707.9a-b: the copy is 0/0 and keeps this ability; its
        // counters stay (122.2).
        Ability::activated(
            vec![Cost::Mana(cost("{2}"))],
            vec![TargetSpec::object(
                ObjectFilter::card_in_exile()
                    .with_type(CardType::Creature)
                    .exiled_with_source(),
            )],
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions {
                    power_toughness: Some((0, 0)),
                    ..Default::default()
                },
                keep_this_ability: true,
                until_end_of_turn: false,
            },
        )
        .with_text("{2}: Mimeoplasm becomes a copy of target creature card exiled with it, except it's 0/0 and has this ability."),
    )
}
