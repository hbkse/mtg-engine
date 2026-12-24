use crate::ids::ORCISH_CANNONADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Orcish Cannonade: Orcish Cannonade deals 2 damage to any target and 3 damage to you.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORCISH_CANNONADE, "Orcish Cannonade", "{1}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(2)),
                    (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(3)),
                ],
            ),
            Effect::draw(1),
        ]),
    )
}
