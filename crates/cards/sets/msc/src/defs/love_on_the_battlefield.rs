use crate::helpers::*;
use crate::ids::LOVE_ON_THE_BATTLEFIELD;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Love on the Battlefield: Whenever you attack with exactly two creatures, those creatures gain first strike until end of turn, then draw a card. Whenever either of those creatures deals combat damage to a player this combat, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    // "Those creatures": the ones you attacked with this combat.
    let those_creatures = || Objects::InEvents {
        event: Box::new(EventFilter::attacked(Who::You)),
        window: Window::ThisCombat,
        role: EventRole::Object,
    };
    CardDefinition::enchantment(LOVE_ON_THE_BATTLEFIELD, "Love on the Battlefield", "{1}{U}{R}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::attacked(Who::You)
                    .with(EventPredicate::AmountAtLeast(2))
                    .with(EventPredicate::AmountAtMost(2)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(those_creatures(), Keyword::FirstStrike),
                Effect::draw(1),
                // Rules 603.7b-c: a delayed trigger for each of them, for as
                // long as it's a creature that attacked this combat.
                Effect::ForEachObject {
                    what: those_creatures(),
                    effect: Box::new(Effect::seq(vec![
                        Effect::call("that creature", Objects::Affected),
                        Effect::delayed(
                            DelayedAt::whenever_for_as_long_as(
                                Trigger::deals_damage(
                                    ObjectFilter::permanent()
                                        .among(Objects::named("that creature")),
                                    Some(true),
                                    DamageRecipient::Player(Who::Any),
                                ),
                                ForAsLongAs::Matches {
                                    what: Objects::Affected,
                                    filter: ObjectFilter::permanent().declared_this_combat(true),
                                },
                            ),
                            plus_one_counter_on(Objects::Triggering),
                        ),
                    ])),
                },
            ]),
        )
        .with_text("Whenever you attack with exactly two creatures, those creatures gain first strike until end of turn, then draw a card. Whenever either of those creatures deals combat damage to a player this combat, put a +1/+1 counter on it."),
    )
}
