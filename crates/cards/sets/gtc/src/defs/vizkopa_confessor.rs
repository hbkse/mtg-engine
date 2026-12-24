use crate::ids::VIZKOPA_CONFESSOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vizkopa Confessor: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// When this creature enters, pay any amount of life. Target opponent reveals that many cards from their hand. You choose one of them and exile it.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent);
    CardDefinition::creature(
        VIZKOPA_CONFESSOR,
        "Vizkopa Confessor",
        "{3}{W}{B}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(Ability::extort())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            // Rule 119.4: any amount (0 included) up to your life total is
            // chosen, then paid; declining the payment is paying nothing.
            Effect::seq(vec![
                Effect::ChooseNumber {
                    min: 0,
                    max: Some(Amount::LifeOf(PlayerRef::Controller)),
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::ChosenNumber,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        // The opponent reveals that many cards of their choice
                        // (all of them, with fewer in hand).
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Target(0),
                            filter: their_hand(),
                            count: Amount::ChosenNumber,
                            add_to_chosen: false,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }.named("chosen"),
                        Effect::Reveal(Objects::named("chosen")).named("revealed"),
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: their_hand().among(Objects::named("revealed")),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }.named("picked"),
                        Effect::exile(Objects::named("picked")),
                    ]))),
                    otherwise: None,
                },
            ]),
        )
        .with_text("When this creature enters, pay any amount of life. Target opponent reveals that many cards from their hand. You choose one of them and exile it."),
    )
}
