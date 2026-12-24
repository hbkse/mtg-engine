use crate::ids::WATERSPOUT_WARDEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Waterspout Warden: Whenever this creature attacks, if another creature entered the battlefield under your control this turn, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATERSPOUT_WARDEN,
        "Waterspout Warden",
        "{2}{U}",
        &["Frog", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::Happened {
                // Rule 110.2: under your control as it entered.
                event: EventFilter::enters(ObjectFilter::creature().other()).by(Who::You),
                window: Window::ThisTurn,
            },
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Whenever this creature attacks, if another creature entered the battlefield under your control this turn, this creature gains flying until end of turn."),
    )
}
