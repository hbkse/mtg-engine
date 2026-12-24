use crate::helpers::*;
use crate::ids::COMPLETE_THE_CIRCUIT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Complete the Circuit: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// You may cast sorcery spells this turn as though they had flash.
// When you next cast an instant or sorcery spell this turn, copy that spell twice. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMPLETE_THE_CIRCUIT, "Complete the Circuit", "{5}{U}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 611.2c: a rules change for the rest of the turn.
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::CastAsThoughFlash {
                        spells: ObjectFilter::spell().with_type(CardType::Sorcery),
                    },
                )]),
                // Rule 603.7b: a delayed trigger that ends with the turn.
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering).times(2)),
                    targets: vec![],
                    this_turn: true,
                },
            ]),
        )
}
