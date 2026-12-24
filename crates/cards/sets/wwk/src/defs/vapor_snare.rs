use crate::ids::VAPOR_SNARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vapor Snare: Enchant creature
// You control enchanted creature.
// At the beginning of your upkeep, sacrifice this Aura unless you return a land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(VAPOR_SNARE, "Vapor Snare", "{4}{U}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rules 118.12 / 118.3: returning a land is the cost; with
                // none it can't be paid.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::return_to_hand(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this Aura unless you return a land you control to its owner's hand."),
        )
}
