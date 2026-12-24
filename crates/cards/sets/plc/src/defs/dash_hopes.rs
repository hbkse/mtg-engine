use crate::ids::DASH_HOPES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Dash Hopes: When you cast this spell, any player may pay 5 life. If a player does, counter Dash Hopes.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DASH_HOPES, "Dash Hopes", "{B}{B}")
        .with_ability(
            // Each player in turn, starting with you, may pay; the rest are
            // still offered it after one does.
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::Life {
                            amount: Amount::Fixed(5),
                        },
                        then: Some(Box::new(Effect::counter(Objects::Triggering))),
                        otherwise: None,
                    }),
                },
            )
            .with_text("When you cast this spell, any player may pay 5 life. If a player does, counter Dash Hopes."),
        )
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
