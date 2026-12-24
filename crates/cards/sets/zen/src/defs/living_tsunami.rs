use crate::ids::LIVING_TSUNAMI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Living Tsunami: Flying
// At the beginning of your upkeep, sacrifice this creature unless you return a land you control to its owner's hand.
pub fn card() -> CardDefinition {
    let land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::creature(LIVING_TSUNAMI, "Living Tsunami", "{2}{U}{U}", &["Elemental"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rules 118.12 / 118.3: returning a land is the cost; with
                // none it can't be paid.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::return_to_hand(land()),
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this creature unless you return a land you control to its owner's hand."),
        )
}
