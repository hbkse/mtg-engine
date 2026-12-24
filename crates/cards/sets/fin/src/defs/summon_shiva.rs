use crate::helpers::*;
use crate::ids::SUMMON_SHIVA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Summon: Shiva: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Heavenly Strike — Tap target creature an opponent controls. Put a stun counter on it.
// III — Diamond Dust — Draw a card for each tapped creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_SHIVA, "Summon: Shiva", "{3}{U}{U}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Elemental"])
        .with_pt(4, 5)
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::object(opponents_creature())],
                tap_and_stun(Objects::Target(0)),
            )
            .with_text("I, II — Heavenly Strike — Tap target creature an opponent controls. Put a stun counter on it."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(opponents_creature().tapped(true)),
                },
            )
            .with_text("III — Diamond Dust — Draw a card for each tapped creature your opponents control."),
        )
}
