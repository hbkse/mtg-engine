use crate::ids::MOTIVATED_PONY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Motivated Pony: Trample, haste
// Whenever this creature attacks, attacking creatures get +1/+1 until end of turn. If a Food entered the battlefield under your control this turn, untap those creatures and they get an additional +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOTIVATED_PONY, "Motivated Pony", "{4}{G}", &["Horse"], 3, 3)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::call(
                        "those",
                        Objects::Matching(ObjectFilter::creature().attacking()),
                    ),
                    Effect::pump(Objects::named("those"), 1, 1),
                    Effect::when(
                        // Rule 110.2: under your control as it entered.
                        Condition::Happened {
                            event: EventFilter::enters(ObjectFilter::permanent().subtype("Food"))
                                .by(Who::You),
                            window: Window::ThisTurn,
                        },
                        Effect::seq(vec![
                            Effect::Untap(Objects::named("those")),
                            Effect::pump(Objects::named("those"), 2, 2),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever this creature attacks, attacking creatures get +1/+1 until end of turn. If a Food entered the battlefield under your control this turn, untap those creatures and they get an additional +2/+2 until end of turn."),
        )
}
