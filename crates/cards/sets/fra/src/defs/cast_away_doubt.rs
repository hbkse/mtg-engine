use crate::ids::CAST_AWAY_DOUBT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Cast Away Doubt: Draw two cards. Cast Away Doubt deals 2 damage to each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAST_AWAY_DOUBT, "Cast Away Doubt", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachPlayer),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
