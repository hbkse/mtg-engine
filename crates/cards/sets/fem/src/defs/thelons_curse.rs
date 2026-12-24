use crate::helpers::*;
use crate::ids::THELONS_CURSE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Thelon's Curse: Blue creatures don't untap during their controllers' untap steps.
// At the beginning of each player's upkeep, that player may choose any number of tapped blue creatures they control and pay {U} for each creature chosen this way. If the player does, untap those creatures.
pub fn card() -> CardDefinition {
    let chosen = || count(ObjectFilter::creature().among(Objects::named("chosen")));
    CardDefinition::enchantment(THELONS_CURSE, "Thelon's Curse", "{G}{G}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().color(Color::Blue),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(vec![
                    Effect::choose_any_number(
                        PlayerRef::Triggering,
                        ObjectFilter::creature()
                            .color(Color::Blue)
                            .tapped(true)
                            .triggering_player_controls(),
                    )
                    .named("chosen"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: chosen(),
                            n: 1,
                        },
                        Effect::PayOrElse {
                            payer: PlayerRef::Triggering,
                            cost: ResolutionCost::Times {
                                cost: Box::new(ResolutionCost::Mana {
                                    mana: cost("{U}"),
                                    life: 0,
                                }),
                                times: chosen(),
                            },
                            then: Some(Box::new(Effect::Untap(Objects::named("chosen")))),
                            otherwise: None,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of each player's upkeep, that player may choose any number of tapped blue creatures they control and pay {U} for each creature chosen this way. If the player does, untap those creatures."),
        )
}
