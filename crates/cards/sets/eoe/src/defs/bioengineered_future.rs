use crate::helpers::*;
use crate::ids::BIOENGINEERED_FUTURE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bioengineered Future: When this enchantment enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// Each creature you control enters with an additional +1/+1 counter on it for each land that entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BIOENGINEERED_FUTURE, "Bioengineered Future", "{1}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
            )
            .with_text("When this enchantment enters, create a Lander token."),
        )
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: creatures_you_control(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::CountEvents {
                // Rule 110.2: under your control as it entered.
                event: EventFilter::enters(ObjectFilter::permanent().with_type(Land)).by(Who::You),
                window: Window::ThisTurn,
            },
            condition: None,
        }))
}
