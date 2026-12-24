use crate::helpers::*;
use crate::ids::ADAPTIVE_OMNITOOL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Adaptive Omnitool: Equipped creature gets +1/+1 for each artifact you control.
// Whenever equipped creature attacks, look at the top six cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ADAPTIVE_OMNITOOL, "Adaptive Omnitool", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: artifacts_you_control(),
            toughness: artifacts_you_control(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever equipped creature attacks, look at the top six cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(Ability::equip("{3}"))
}
