use crate::ids::WORLD_AT_WAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// World at War: After the second main phase this turn, there's an additional combat phase followed by an additional main phase. At the beginning of that combat, untap all creatures that attacked this turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORLD_AT_WAR, "World at War", "{3}{R}{R}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 500.8.
                Effect::AdditionalCombatAndMainPhase {
                    after_main_phase: Some(2),
                },
                // Rule 603.7a; ruling: every creature that attacked this
                // turn, whoever controls it.
                Effect::delayed(
                    DelayedAt::BeginningOfAddedCombat(None),
                    Effect::Untap(Objects::Matching(
                        ObjectFilter::creature().attacked_this_turn(),
                    )),
                ),
            ]),
        )
}
