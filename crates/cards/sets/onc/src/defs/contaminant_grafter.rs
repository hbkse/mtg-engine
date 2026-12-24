use crate::helpers::*;
use crate::ids::CONTAMINANT_GRAFTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Contaminant Grafter: Trample, toxic 1
// Whenever one or more creatures you control deal combat damage to one or more players, proliferate.
// Corrupted — At the beginning of your end step, if an opponent has three or more poison counters, draw a card, then you may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONTAMINANT_GRAFTER, "Contaminant Grafter", "{4}{G}", &["Phyrexian", "Druid"], 5, 5)
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::toxic(1))
.with_ability(Ability::triggered(
    Trigger::OneOrMore(EventFilter::player_dealt_damage(Who::Any, Some(true)).source(creatures_you_control())),
    vec![],
    Effect::Proliferate,
).with_text("Whenever one or more creatures you control deal combat damage to one or more players, proliferate."))
.with_ability(Ability::triggered_if(
    Trigger::your_end_step(),
    corrupted(),
    vec![],
    Effect::seq(vec![
        Effect::draw(1),
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::Stay,
            together: vec![],
        },
    ]),
).with_text("Corrupted — At the beginning of your end step, if an opponent has three or more poison counters, draw a card, then you may put a land card from your hand onto the battlefield."))
}
