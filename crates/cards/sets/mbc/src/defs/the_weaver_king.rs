use crate::helpers::*;
use crate::ids::THE_WEAVER_KING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// The Weaver King: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever The Weaver King deals combat damage to a player, they mill that many cards. Then for each opponent, put a creature card from that player's graveyard that was put there from their library this turn onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WEAVER_KING,
        "The Weaver King",
        "{4}{U}{B}",
        &["Horror", "Wizard"],
        3,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Triggering,
                    count: Amount::EventAmount,
                },
                // Two players: the one opponent's graveyard.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(PlayerRef::EachOpponent),
                    filter: ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .events_this_turn(
                            EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Library)
                                .to(FilterZone::Graveyard),
                            EventRole::Object,
                        ),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever The Weaver King deals combat damage to a player, they mill that many cards. Then for each opponent, put a creature card from that player's graveyard that was put there from their library this turn onto the battlefield under your control."),
    )
}
