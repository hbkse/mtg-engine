use crate::ids::VISAGE_OF_BOLAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Visage of Bolas: When this artifact enters, you may search your library and/or graveyard for a card named Nicol Bolas, the Deceiver, reveal it, and put it into your hand. If you search your library this way, shuffle.
// {T}: Add {U}, {B}, or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VISAGE_OF_BOLAS, "Visage of Bolas", "{4}")
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_and_or(
                vec![CardSource::Library, CardSource::Graveyard],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: ObjectFilter::in_zone(FilterZone::Any).named("Nicol Bolas, the Deceiver"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        })
        .with_text("When this artifact enters, you may search your library and/or graveyard for a card named Nicol Bolas, the Deceiver, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
    .with_ability(Ability::tap_for_mana_of_choice(&[
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
    ]))
}
