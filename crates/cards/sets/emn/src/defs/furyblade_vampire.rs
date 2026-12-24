use crate::ids::FURYBLADE_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Furyblade Vampire: Trample
// At the beginning of combat on your turn, you may discard a card. If you do, this creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURYBLADE_VAMPIRE,
        "Furyblade Vampire",
        "{1}{R}",
        &["Vampire", "Berserker"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::pump_self(3, 0))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may discard a card. If you do, this creature gets +3/+0 until end of turn."),
    )
}
