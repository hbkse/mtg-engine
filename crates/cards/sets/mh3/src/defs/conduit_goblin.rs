use crate::helpers::creatures_you_control;
use crate::ids::CONDUIT_GOBLIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Conduit Goblin: When this creature enters, you get {E}{E} (two energy counters).
// At the beginning of combat on your turn, you may pay {E}. If you do, another target creature you control gets +1/+0 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONDUIT_GOBLIN, "Conduit Goblin", "{R}{W}", &["Goblin", "Warrior"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(1),
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::pump(0, 1, 0),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of combat on your turn, you may pay {E}. If you do, another target creature you control gets +1/+0 and gains haste until end of turn."),
        )
}
