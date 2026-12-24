use crate::helpers::*;
use crate::ids::ZURGO_STORMRENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Zurgo Stormrender: Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.)
// Whenever a creature token you control leaves the battlefield, draw a card if it was attacking. Otherwise, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZURGO_STORMRENDER, "Zurgo Stormrender", "{R}{W}{B}", &["Orc", "Warrior"], 3, 3)
        .legendary()
        .with_ability(Ability::mobilize(1))
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(creatures_you_control().token(true)),
                vec![],
                // Rule 608.2h: whether it was attacking as it left.
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::in_zone(FilterZone::Any).attacking(),
                    },
                    Effect::draw(1),
                    lose(1, PlayerRef::EachOpponent),
                ),
            )
            .with_text("Whenever a creature token you control leaves the battlefield, draw a card if it was attacking. Otherwise, each opponent loses 1 life."),
        )
}
