use crate::helpers::*;
use crate::ids::HARALD_UNITES_THE_ELVES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Harald Unites the Elves: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Mill three cards. You may put an Elf or Tyvar card from your graveyard onto the battlefield.
// II — Put a +1/+1 counter on each Elf you control.
// III — Whenever an Elf you control attacks this turn, target creature an opponent controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(HARALD_UNITES_THE_ELVES, "Harald Unites the Elves", "{2}{B}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard()
                            .subtype("Elf")
                            .subtype("Tyvar"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("I — Mill three cards. You may put an Elf or Tyvar card from your graveyard onto the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Elf")),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("II — Put a +1/+1 counter on each Elf you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::delayed_targeting(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(
                        creatures_you_control().subtype("Elf"),
                    ))),
                    vec![TargetSpec::object(opponents_creature())],
                    Effect::pump(0, -1, -1),
                ),
            )
            .with_text("III — Whenever an Elf you control attacks this turn, target creature an opponent controls gets -1/-1 until end of turn."),
        )
}
