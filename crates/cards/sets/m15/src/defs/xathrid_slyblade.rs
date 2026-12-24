use crate::helpers::*;
use crate::ids::XATHRID_SLYBLADE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Xathrid Slyblade: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// {3}{B}: Until end of turn, this creature loses hexproof and gains first strike and deathtouch. (It deals combat damage before creatures without first strike. Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XATHRID_SLYBLADE,
        "Xathrid Slyblade",
        "{2}{B}",
        &["Human", "Assassin"],
        2,
        1,
    )
    .with_keywords(&[Hexproof])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}")],
            vec![],
            // Rule 613.1f: both in layer 6.
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Hexproof],
                    add_abilities: vec![Ability::Keyword(FirstStrike), Ability::Keyword(Deathtouch)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{3}{B}: Until end of turn, this creature loses hexproof and gains first strike and deathtouch."),
    )
}
