use crate::helpers::*;
use crate::ids::DREAM_TIDES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Dream Tides: Creatures don't untap during their controllers' untap steps.
// At the beginning of each player's upkeep, that player may choose any number of tapped nongreen creatures they control and pay {2} for each creature chosen this way. If the player does, untap those creatures.
pub fn card() -> CardDefinition {
    let chosen = || count(ObjectFilter::creature().among(Objects::named("chosen")));
    CardDefinition::enchantment(DREAM_TIDES, "Dream Tides", "{2}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::ActivePlayer,
                        filter: ObjectFilter::creature()
                            .not_color(Color::Green)
                            .tapped(true)
                            .controlled_by(ControllerFilter::ActivePlayer),
                        count: Amount::Fixed(i32::MAX),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: chosen(),
                            n: 1,
                        },
                        Effect::PayOrElse {
                            payer: PlayerRef::ActivePlayer,
                            cost: ResolutionCost::ManaAmount {
                                amount: Amount::Scaled(Box::new(chosen()), 2),
                            },
                            then: Some(Box::new(Effect::Untap(Objects::named("chosen")))),
                            otherwise: None,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of each player's upkeep, that player may choose any number of tapped nongreen creatures they control and pay {2} for each creature chosen this way. If the player does, untap those creatures."),
        )
}
