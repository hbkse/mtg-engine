use crate::helpers::*;
use crate::ids::WELCOME_THE_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::FilterZone;

// Welcome the Dead: Draw two cards, then discard a card and you lose 2 life. Create X tapped 2/2 black Zombie Druid creature tokens, where X is the number of cards that were put into your graveyard from your hand or library this turn.
// Flashback {5}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let put_into_your_graveyard_from = |zone| {
        Box::new(Amount::count_this_turn(
            EventFilter::new(EventKind::ZoneChange)
                .from(zone)
                .to(FilterZone::Graveyard)
                .with(EventPredicate::PlayerIs(PlayerRef::Controller)),
        ))
    };
    CardDefinition::sorcery(WELCOME_THE_DEAD, "Welcome the Dead", "{3}{B}")
        .with_ability(Ability::flashback("{5}{B}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                discard(1),
                lose(2, PlayerRef::Controller),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("tdm", token_ids::ZOMBIE_DRUID),
                    Amount::Minus(
                        put_into_your_graveyard_from(FilterZone::Library),
                        Box::new(Amount::Scaled(
                            put_into_your_graveyard_from(FilterZone::Hand),
                            -1,
                        )),
                    ),
                )
                .tokens_tapped(),
            ]),
        )
}
