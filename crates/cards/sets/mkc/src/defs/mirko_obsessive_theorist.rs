use crate::helpers::*;
use crate::ids::MIRKO_OBSESSIVE_THEORIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Mirko, Obsessive Theorist: Flying, vigilance
// Whenever you surveil, put a +1/+1 counter on Mirko.
// At the beginning of your end step, you may return target creature card with power less than Mirko's from your graveyard to the battlefield with a finality counter on it. (If it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRKO_OBSESSIVE_THEORIST,
        "Mirko, Obsessive Theorist",
        "{1}{U}{B}",
        &["Vampire", "Detective"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::surveils(Who::You),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you surveil, put a +1/+1 counter on Mirko."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_power_amount(Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    -1,
                )),
            )],
            Effect::Optional {
                effect: Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                }),
            },
        )
        .with_text("At the beginning of your end step, you may return target creature card with power less than Mirko's from your graveyard to the battlefield with a finality counter on it."),
    )
}
