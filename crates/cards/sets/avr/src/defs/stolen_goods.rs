use crate::ids::STOLEN_GOODS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Stolen Goods: Target opponent exiles cards from the top of their library until they exile a nonland card. Until end of turn, you may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STOLEN_GOODS, "Stolen Goods", "{3}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ExileFromTopUntil {
                player: PlayerRef::Target(0),
                until: ExileUntil::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                ),
                with_source: false,
            }
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                free: true,
                until: PlayUntil::EndOfTurn,
                cast_only: true,
                terms: PlayTerms::default(),
            },
        ]),
    )
}
