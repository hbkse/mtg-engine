use crate::helpers::*;
use crate::ids::MAGNETIC_MOUNTAIN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Magnetic Mountain: Blue creatures don't untap during their controllers' untap steps.
// At the beginning of each player's upkeep, that player may choose any number of tapped blue creatures they control and pay {4} for each creature chosen this way. If the player does, untap those creatures.
pub fn card() -> CardDefinition {
    let chosen = || count(ObjectFilter::creature().among(Objects::named("chosen")));
    CardDefinition::enchantment(MAGNETIC_MOUNTAIN, "Magnetic Mountain", "{1}{R}{R}")
        // Rule 502.3: they stay tapped in the untap step.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().color(Color::Blue),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Triggering,
                        filter: ObjectFilter::creature()
                            .color(Color::Blue)
                            .tapped(true)
                            .controlled_by(ControllerFilter::TriggeringPlayer),
                        count: Amount::Fixed(i32::MAX),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    // Rule 118.12: {4} for each creature chosen, computed
                    // as the cost is asked for.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: chosen(),
                            n: 1,
                        },
                        Effect::PayOrElse {
                            payer: PlayerRef::Triggering,
                            cost: ResolutionCost::ManaAmount {
                                amount: Amount::Scaled(Box::new(chosen()), 4),
                            },
                            then: Some(Box::new(Effect::Untap(Objects::named("chosen")))),
                            otherwise: None,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of each player's upkeep, that player may choose any number of tapped blue creatures they control and pay {4} for each creature chosen this way. If the player does, untap those creatures."),
        )
}
