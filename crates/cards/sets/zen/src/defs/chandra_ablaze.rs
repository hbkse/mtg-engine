use crate::helpers::*;
use crate::ids::CHANDRA_ABLAZE;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Chandra Ablaze: +1: Discard a card. If a red card is discarded this way, Chandra deals 4 damage to any target.
// −2: Each player discards their hand, then draws three cards.
// −7: Cast any number of red instant and/or sorcery cards from your graveyard without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(CHANDRA_ABLAZE, "Chandra Ablaze", "{4}{R}{R}", "Chandra", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    discard(1),
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::discarded(Who::You)
                                .object(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red)),
                            window: Window::ThisResolution,
                        },
                        Effect::damage(4, 0),
                    ),
                ]),
            )
            .with_text("+1: Discard a card. If a red card is discarded this way, Chandra deals 4 damage to any target."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::EachPlayer,
                        count: None,
                    },
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: mtg_engine_core::effect::Amount::Fixed(3),
                        }),
                    },
                ]),
            )
            .with_text("−2: Each player discards their hand, then draws three cards."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::cast_any_number(
                    Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .color(Color::Red)
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    ),
                    true,
                ),
            )
            .with_text("−7: Cast any number of red instant and/or sorcery cards from your graveyard without paying their mana costs."),
        )
}
