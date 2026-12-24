use crate::helpers::*;
use crate::ids::VOLTSTORM_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Voltstorm Angel: Flying
// When this creature enters, you get {E}{E}{E} (three energy counters).
// At the beginning of combat on your turn, you may pay {E}{E}. When you do, choose one —
// • This creature gains vigilance and lifelink until end of turn.
// • Other creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOLTSTORM_ANGEL, "Voltstorm Angel", "{3}{W}{W}", &["Angel"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
                .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(2),
                    },
                    // Rules 603.12, 700.2d: a modal reflexive triggered
                    // ability.
                    then: Some(Box::new(Effect::reflexive_modal(
                        vec![
                            (
                                vec![],
                                Effect::seq(vec![
                                    Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                                    Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                                ]),
                            ),
                            (
                                vec![],
                                Effect::pump(
                                    Objects::Matching(creatures_you_control().other()),
                                    1,
                                    1,
                                ),
                            ),
                        ],
                        Amount::Fixed(1),
                        false,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of combat on your turn, you may pay {E}{E}. When you do, choose one —\n• This creature gains vigilance and lifelink until end of turn.\n• Other creatures you control get +1/+1 until end of turn."),
        )
}
