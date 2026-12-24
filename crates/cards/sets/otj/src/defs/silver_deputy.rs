use crate::ids::SILVER_DEPUTY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silver Deputy: When this creature enters, you may search your library for a basic land card or a Desert card, reveal it, then shuffle and put it on top.
// {T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVER_DEPUTY, "Silver Deputy", "{2}", &["Mercenary"], 1, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().any_of(vec![
                        ObjectFilter::basic_land_card_in_library(),
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Land)
                            .subtype("Desert"),
                    ]),
                    1,
                    CardDestination::TopOfLibrary,
                )),
            })
            .with_text("When this creature enters, you may search your library for a basic land card or a Desert card, reveal it, then shuffle and put it on top."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::pump(0, 1, 0),
            )
            .with_text("{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."),
        )
}
