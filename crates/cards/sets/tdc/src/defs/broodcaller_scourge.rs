use crate::helpers::*;
use crate::ids::BROODCALLER_SCOURGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Broodcaller Scourge: Flying
// Whenever one or more Dragons you control deal combat damage to a player, you may put a permanent card with mana value less than or equal to that damage from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    let dragons_damage = || {
        EventFilter::player_dealt_damage(Who::Any, Some(true))
            .source(ObjectFilter::permanent().subtype("Dragon").you_control())
    };
    CardDefinition::creature(BROODCALLER_SCOURGE, "Broodcaller Scourge", "{5}{G}{G}", &["Dragon"], 5, 7)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rule 603.2c: once for the Dragons' damage dealt together.
            Ability::triggered(
                Trigger::OneOrMore(dragons_damage()),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: permanent_card(FilterZone::Hand)
                        .max_mana_value_amount(
                        // "That damage": what those Dragons dealt in the
                        // combat damage step that triggered this.
                        Amount::SumEvents {
                            event: dragons_damage(),
                            window: Window::ThisStep,
                        },
                    ),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("Whenever one or more Dragons you control deal combat damage to a player, you may put a permanent card with mana value less than or equal to that damage from your hand onto the battlefield."),
        )
}
