use crate::helpers::*;
use crate::ids::GIMLI_MOURNFUL_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gimli, Mournful Avenger: Gimli has indestructible as long as two or more creatures died under your control this turn.
// Whenever another creature you control dies, put a +1/+1 counter on Gimli. When this ability resolves for the third time this turn, Gimli fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIMLI_MOURNFUL_AVENGER,
        "Gimli, Mournful Avenger",
        "{1}{R}{G}",
        &["Dwarf", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::dies(creatures_you_control()),
                window: Window::ThisTurn,
            },
            n: 2,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 3,
                    },
                    // Rule 603.12: a reflexive triggered ability.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(opponents_creature()).optional()],
                        effect: Box::new(Effect::Fight {
                            a: Objects::This,
                            b: Objects::Target(0),
                        }),
                    },
                ),
            ]),
        )
        .with_text("Whenever another creature you control dies, put a +1/+1 counter on Gimli. When this ability resolves for the third time this turn, Gimli fights up to one target creature you don't control."),
    )
}
