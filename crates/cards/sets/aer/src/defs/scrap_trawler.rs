use crate::ids::SCRAP_TRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scrap Trawler: Whenever this creature dies or another artifact you control is put into a graveyard from the battlefield, return to your hand target artifact card in your graveyard with lesser mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRAP_TRAWLER, "Scrap Trawler", "{3}", &["Construct"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            // The artifact that went to the graveyard is judged as it last
            // existed.
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_dies(),
                    Trigger::put_into_graveyard_from(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .other(),
                        FilterZone::Battlefield,
                    ),
                ]),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Artifact)
                        .max_mana_value_amount(Amount::Plus(
                            Box::new(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            }),
                            -1,
                        )),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Whenever this creature dies or another artifact you control is put into a graveyard from the battlefield, return to your hand target artifact card in your graveyard with lesser mana value."),
        )
}
