use crate::ids::THE_FLAME_OF_KELD;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Flame of Keld: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Discard your hand.
// II — Draw two cards.
// III — If a red source you control would deal damage to a permanent or player this turn, it deals that much damage plus 2 to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_FLAME_OF_KELD, "The Flame of Keld", "{1}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
            )
            .with_text("I — Discard your hand."),
        )
        .with_ability(
            Ability::chapter(&[2], vec![], Effect::draw(2)).with_text("II — Draw two cards."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                // Rules 614.1a / 611.2c: a replacement effect for the rest of the turn.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::DamageDealt {
                        source: ObjectFilter::in_zone(FilterZone::Any)
                            .you_control()
                            .color(Color::Red),
                        opponents_only: false,
                        to_player: None,
                        combat: None,
                        to: None,
                    },
                    instead: Instead::Plus(Amount::Fixed(2)),
                })]),
            )
            .with_text("III — If a red source you control would deal damage to a permanent or player this turn, it deals that much damage plus 2 to that permanent or player instead."),
        )
}
