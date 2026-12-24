use crate::helpers::*;
use crate::ids::THE_AESIR_ESCAPE_VALHALLA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// The Aesir Escape Valhalla: (As this Saga enters and after your draw step, add a lore counter.)
// I — Exile a permanent card from your graveyard. You gain life equal to its mana value.
// II — Put a number of +1/+1 counters on target creature you control equal to the mana value of the exiled card.
// III — Return this Saga and the exiled card to their owner's hand.
pub fn card() -> CardDefinition {
    let mana_value_of = |what: Objects| Amount::Aggregate {
        over: what,
        what: Aggregate::TotalManaValue,
    };
    CardDefinition::saga(THE_AESIR_ESCAPE_VALHALLA, "The Aesir Escape Valhalla", "{2}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: permanent_card(FilterZone::Graveyard),
                        min: 1,
                        max: 1,
                        destination: CardDestination::ExileWithSource,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("exiled"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: mana_value_of(Objects::named("exiled")),
                    },
                ]),
            )
            .with_text("I — Exile a permanent card from your graveyard. You gain life equal to its mana value."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature().you_control()],
                // Rule 607.2a: the card its first chapter exiled.
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: mana_value_of(Objects::ExiledWithThis),
                },
            )
            .with_text("II — Put a number of +1/+1 counters on target creature you control equal to the mana value of the exiled card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                // Both at once.
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::attached_self(),
                        ObjectFilter::card_in_exile().exiled_with_source(),
                    ]),
                )),
            )
            .with_text("III — Return this Saga and the exiled card to their owner's hand."),
        )
}
