use crate::helpers::*;
use crate::ids::SAGES_DOUSING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sage's Dousing: Counter target spell unless its controller pays {3}. If you control a Wizard, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAGES_DOUSING, "Sage's Dousing", "{2}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Wizard"])
        .spell(
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::Mana {
                        mana: cost("{3}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
                // Whether or not it was countered or paid.
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Wizard")),
                    Effect::draw(1),
                ),
            ]),
        )
}
