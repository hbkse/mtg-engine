use crate::helpers::*;
use crate::ids::INVASION_OF_ELDRAINE_PRICKLE_FAERIES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Invasion of Eldraine: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, target opponent discards two cards.
// // Prickle Faeries: Flying
// At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this creature deals 2 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_ELDRAINE_PRICKLE_FAERIES,
        "Invasion of Eldraine",
        "{3}{B}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .with_text("When this Siege enters, target opponent discards two cards."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_ELDRAINE_PRICKLE_FAERIES,
            "Prickle Faeries",
            "",
            &["Faerie"],
            2,
            2,
        )
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rule 603.4.
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                    ),
                    n: 3,
                })),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this creature deals 2 damage to them."),
        ),
    )
}
