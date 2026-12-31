use crate::helpers::*;
use crate::ids::CURSE_OF_THE_SWINE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Curse of the Swine: Exile X target creatures. For each creature exiled this way, its controller creates a 2/2 green Boar creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CURSE_OF_THE_SWINE, "Curse of the Swine", "{X}{U}{U}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget),
            // Rule 608.2h: a creature, and whoever controlled it, as it left
            // the battlefield.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("ths", token_ids::BOAR_2_2_GREEN),
                    Amount::CountEvents {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Battlefield)
                            .to(FilterZone::Exile)
                            .object(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .with_type(CardType::Creature),
                            )
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                )),
            },
        ]),
    )
}
