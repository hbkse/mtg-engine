use crate::ids::NISSAS_ENCOURAGEMENT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nissa's Encouragement: Search your library and graveyard for a card named Forest, a card named Brambleweft Behemoth, and a card named Nissa, Genesis Mage. Reveal those cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NISSAS_ENCOURAGEMENT, "Nissa's Encouragement", "{4}{G}").spell(
        vec![],
        {
            let named = |n: &str| ObjectFilter::in_zone(FilterZone::Any).named(n);
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![CardSource::Library, CardSource::Graveyard]),
                filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    named("Forest"),
                    named("Brambleweft Behemoth"),
                    named("Nissa, Genesis Mage"),
                ]),
                min: 0,
                max: 3,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![Together::EachMatchesADifferent(vec![
                    named("Forest"),
                    named("Brambleweft Behemoth"),
                    named("Nissa, Genesis Mage"),
                ])],
            }
        },
    )
}
