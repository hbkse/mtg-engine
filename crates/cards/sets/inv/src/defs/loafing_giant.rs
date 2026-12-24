use crate::helpers::*;
use crate::ids::LOAFING_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageShield, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Loafing Giant: Whenever this creature attacks or blocks, mill a card. If a land card was milled this way, prevent all combat damage this creature would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOAFING_GIANT, "Loafing Giant", "{4}{R}", &["Giant"], 4, 6).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }.named("milled"),
                Effect::when(
                    // Rule 701.17d: any of them, if several were milled.
                    one_exists(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("milled"))
                            .with_type(CardType::Land),
                    ),
                    DamageShield::dealt_by(Objects::This).combat().effect(),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks or blocks, mill a card. If a land card was milled this way, prevent all combat damage this creature would deal this turn."),
    )
}
