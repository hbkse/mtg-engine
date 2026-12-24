use crate::helpers::*;
use crate::ids::BLOOD_FOR_THE_BLOOD_GOD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Blood for the Blood God!: This spell costs {1} less to cast for each creature that died this turn.
// Discard your hand, then draw eight cards. Blood for the Blood God! deals 8 damage to each opponent. Exile Blood for the Blood God!
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        BLOOD_FOR_THE_BLOOD_GOD,
        "Blood for the Blood God!",
        "{8}{B}{B}{R}",
    )
    // Rule 118.7a: only the generic mana.
    .with_ability(Ability::CostsLessBy(Amount::creatures_died_this_turn()))
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
            Effect::draw(8),
            each_opponent_damage(8),
            Effect::exile(Objects::This),
        ]),
    )
}
