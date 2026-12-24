use crate::ids::VODALIAN_MINDSINGER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vodalian Mindsinger: Kicker {1}{R} and/or {1}{G}
// This creature enters with two +1/+1 counters on it for each time it was kicked.
// When this creature enters, gain control of target creature with power less than this creature's power for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_MINDSINGER,
        "Vodalian Mindsinger",
        "{1}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{1}{R}"))
    .with_ability(Ability::kicker("{1}{G}"))
    // Rules 614.1c / 702.33d: the kicker costs paid for the spell it was
    // (400.7d).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::TimesKicked,
            }),
            2,
        ),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Its power as the target is chosen (and checked again as the
            // ability resolves, 608.2b).
            vec![TargetSpec::object(ObjectFilter::creature().max_power_amount(
                Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    -1,
                ),
            ))],
            // Rule 611.2b: the control lasts while you control this.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, gain control of target creature with power less than this creature's power for as long as you control this creature."),
    )
}
