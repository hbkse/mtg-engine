use crate::ids::TIME_OF_ICE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Time of Ice: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Tap target creature an opponent controls. It doesn't untap during its controller's untap step for as long as you control this Saga.
// III — Return all tapped creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::saga(TIME_OF_ICE, "Time of Ice", "{3}{U}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls(),
                )],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    // Rule 611.2b: while you control this Saga.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::YouControlSource,
                        effect: Box::new(Effect::restrict(
                            Objects::Target(0),
                            Restriction::DoesntUntap,
                        )),
                    },
                ]),
            )
            .with_text("I, II — Tap target creature an opponent controls. It doesn't untap during its controller's untap step for as long as you control this Saga."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().tapped(true))),
            )
            .with_text("III — Return all tapped creatures to their owners' hands."),
        )
}
