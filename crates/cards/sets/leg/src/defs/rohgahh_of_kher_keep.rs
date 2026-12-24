use crate::helpers::*;
use crate::ids::ROHGAHH_OF_KHER_KEEP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Rohgahh of Kher Keep: At the beginning of your upkeep, you may pay {R}{R}{R}. If you don't, tap Rohgahh and all creatures named Kobolds of Kher Keep, then an opponent gains control of them.
// Creatures you control named Kobolds of Kher Keep get +2/+2.
pub fn card() -> CardDefinition {
    let kobolds = || ObjectFilter::creature().named("Kobolds of Kher Keep");
    let them = || Objects::named("them");
    CardDefinition::creature(
        ROHGAHH_OF_KHER_KEEP,
        "Rohgahh of Kher Keep",
        "{2}{B}{B}{R}{R}",
        &["Kobold"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}{R}{R}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::seq(vec![
                    Effect::call(
                        "them",
                        Objects::Matching(ObjectFilter::permanent().with(Predicate::AnyOf(vec![
                            ObjectFilter::attached_self(),
                            kobolds(),
                        ]))),
                    ),
                    Effect::Tap(them()),
                    Effect::GainControl {
                        what: them(),
                        player: PlayerRef::EachOpponent,
                        until_end_of_turn: false,
                    },
                ]))),
            },
        )
        .with_text("At the beginning of your upkeep, you may pay {R}{R}{R}. If you don't, tap Rohgahh and all creatures named Kobolds of Kher Keep, then an opponent gains control of them."),
    )
    .with_ability(Ability::anthem(kobolds().you_control(), 2, 2))
}
