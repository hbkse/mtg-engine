use crate::helpers::*;
use crate::ids::MIRROR_WALL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mirror Wall: Defender (This creature can't attack.)
// {W}: This creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRROR_WALL, "Mirror Wall", "{3}{U}", &["Wall"], 3, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![],
                Effect::gain_ability(
                    Objects::This,
                    Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                        filter: ObjectFilter::attached_self(),
                    }),
                ),
            )
            .with_text(
                "{W}: This creature can attack this turn as though it didn't have defender.",
            ),
        )
}
