use crate::helpers::*;
use crate::ids::THE_DESTINED_THIEF;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Destined Thief: The Destined Thief can't be blocked.
// {U}, {T}: Another target creature you control can't be blocked this turn.
// Whenever one or more creatures you control deal combat damage to one or more players, draw a card, then discard a card. If you have a full party, instead draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_DESTINED_THIEF, "The Destined Thief", "{2}{U}", &["Human", "Rogue"], 2, 2)
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{U}, {T}: Another target creature you control can't be blocked this turn."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for damage dealt at the same time.
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![],
            // Rule 700.8c.
            Effect::If {
                condition: full_party(),
                then: Box::new(Effect::draw(3)),
                otherwise: Some(Box::new(draw_then_discard(1, 1))),
            },
        )
        .with_text("Whenever one or more creatures you control deal combat damage to one or more players, draw a card, then discard a card. If you have a full party, instead draw three cards."),
    )
}
