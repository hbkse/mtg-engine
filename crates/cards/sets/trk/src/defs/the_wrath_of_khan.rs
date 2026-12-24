use crate::helpers::*;
use crate::ids::THE_WRATH_OF_KHAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// The Wrath of Khan: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — This Saga deals 4 damage to target creature an opponent controls. At the beginning of the next combat this turn, gain control of that creature until end of turn. Untap it. It gains haste until end of turn.
// II — You may exile a card from your hand. If you do, draw a card.
// III — Each opponent sacrifices a nontoken permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_WRATH_OF_KHAN, "The Wrath of Khan", "{2}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(opponents_creature())],
                Effect::seq(vec![
                    Effect::damage(4, 0),
                    // Rule 603.7: a delayed trigger that ends with the turn;
                    // "that creature" is the target, fixed at creation.
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::step_begins(
                            Step::BeginningOfCombat,
                            Who::Any,
                        ))),
                        Effect::seq(vec![
                            Effect::GainControl {
                                what: Objects::Target(0),
                                player: PlayerRef::Controller,
                                until_end_of_turn: true,
                            },
                            Effect::Untap(Objects::Target(0)),
                            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                        ]),
                    )
                    .this_turn(),
                ]),
            )
            .with_text("I — This Saga deals 4 damage to target creature an opponent controls. At the beginning of the next combat this turn, gain control of that creature until end of turn. Untap it. It gains haste until end of turn."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::in_zone(FilterZone::Hand).you_own(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::exile(Objects::named("chosen")),
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Hand)
                                .to(FilterZone::Exile),
                            window: Window::ThisResolution,
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("II — You may exile a card from your hand. If you do, draw a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::permanent().token(false),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("III — Each opponent sacrifices a nontoken permanent of their choice."),
        )
}
