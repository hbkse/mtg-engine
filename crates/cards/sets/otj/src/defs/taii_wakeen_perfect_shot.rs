use crate::helpers::*;
use crate::ids::TAII_WAKEEN_PERFECT_SHOT;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Taii Wakeen, Perfect Shot: Whenever a source you control deals noncombat damage to a creature equal to that creature's toughness, draw a card.
// {X}, {T}: If a source you control would deal noncombat damage to a permanent or player this turn, it deals that much damage plus X instead.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::in_zone(FilterZone::Any).you_control();
    CardDefinition::creature(
        TAII_WAKEEN_PERFECT_SHOT,
        "Taii Wakeen, Perfect Shot",
        "{R}{W}",
        &["Human", "Mercenary"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        // Rules 120.3 / 603.10a: the creature's toughness as the damage is
        // dealt.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(yours())
                    .object(ObjectFilter::creature())
                    .with(EventPredicate::Combat(false))
                    .with(EventPredicate::AmountEqualsToughness),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a source you control deals noncombat damage to a creature equal to that creature's toughness, draw a card."),
    )
    .with_ability(
        // Rules 614.1a / 611.2c: a replacement effect for the rest of the
        // turn, with this resolution's X (107.3).
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::DamageDealt {
                    source: yours(),
                    opponents_only: false,
                    to_player: None,
                    combat: Some(false),
                    to: None,
                },
                instead: Instead::Plus(Amount::X),
            })]),
        )
        .with_text("{X}, {T}: If a source you control would deal noncombat damage to a permanent or player this turn, it deals that much damage plus X instead."),
    )
}
