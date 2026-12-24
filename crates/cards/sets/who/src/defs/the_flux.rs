use crate::helpers::may_play_top;
use crate::ids::THE_FLUX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayUntil};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// The Flux: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after VI.)
// I — This Saga deals 4 damage to target creature an opponent controls.
// II, III, IV, V — Exile the top card of your library. You may play that card this turn.
// VI — Add six {R}.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_FLUX, "The Flux", "{2}{R}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature().opponent_controls()],
                Effect::damage(4, 0),
            )
            .with_text("I — This Saga deals 4 damage to target creature an opponent controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3, 4, 5],
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("II, III, IV, V — Exile the top card of your library. You may play that card this turn."),
        )
        .with_ability(
            Ability::chapter(
                &[6],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red; 6])),
            )
            .with_text("VI — Add six {R}."),
        )
}
