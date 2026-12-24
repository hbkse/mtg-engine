use crate::helpers::*;
use crate::ids::RITH_LIBERATED_PRIMEVAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Rith, Liberated Primeval: Flying, ward {2}
// Other Dragons you control have ward {2}.
// At the beginning of your end step, if a creature or planeswalker an opponent controlled was dealt excess damage this turn, create a 4/4 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RITH_LIBERATED_PRIMEVAL,
        "Rith, Liberated Primeval",
        "{2}{R}{G}{W}",
        &["Dragon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .subtype("Dragon")
            .you_control()
            .other(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::Happened {
                // Rule 110.2: "an opponent controlled", as the damage was
                // dealt.
                event: EventFilter::new(EventKind::DamageDealt)
                    .object(creature_or_planeswalker())
                    .with(EventPredicate::ControlledThen(Who::Opponent))
                    .with(EventPredicate::Excess),
                window: Window::ThisTurn,
            },
            vec![],
            Effect::create_tokens(token("dmu", token_ids::DRAGON_4_4_RED_FLYING), 1),
        )
        .with_text("At the beginning of your end step, if a creature or planeswalker an opponent controlled was dealt excess damage this turn, create a 4/4 red Dragon creature token with flying."),
    )
}
