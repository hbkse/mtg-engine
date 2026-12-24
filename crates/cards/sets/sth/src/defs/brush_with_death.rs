use crate::helpers::*;
use crate::ids::BRUSH_WITH_DEATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Brush with Death: Buyback {2}{B}{B} (You may pay an additional {2}{B}{B} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Target opponent loses 2 life. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRUSH_WITH_DEATH, "Brush with Death", "{2}{B}")
        .with_ability(Ability::buyback("{2}{B}{B}"))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                lose(2, PlayerRef::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(2),
                },
            ]),
        )
}
