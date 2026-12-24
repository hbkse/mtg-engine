use crate::ids::SPHINXS_DECREE;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::{Effect, ForAsLongAs};
use mtg_engine_core::target::ObjectFilter;

// Sphinx's Decree: Each opponent can't cast instant or sorcery spells during that player's next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPHINXS_DECREE, "Sphinx's Decree", "{1}{W}").spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::ForAsLongAs {
                condition: ForAsLongAs::DuringNextTurn(PlayerRef::ThatPlayer),
                effect: Box::new(Effect::player_gets(
                    PlayerRef::ThatPlayer,
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell().any_type(&[
                            mtg_engine_core::card::CardType::Instant,
                            mtg_engine_core::card::CardType::Sorcery,
                        ]),
                        casters: Who::You,
                    },
                )),
            }),
        },
    )
}
