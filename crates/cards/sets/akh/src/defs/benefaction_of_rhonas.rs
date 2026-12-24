use crate::ids::BENEFACTION_OF_RHONAS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Benefaction of Rhonas: Reveal the top five cards of your library. You may put a creature card and/or an enchantment card from among them into your hand. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BENEFACTION_OF_RHONAS, "Benefaction of Rhonas", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(5)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .any_type(&[CardType::Creature, CardType::Enchantment]),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![Together::EachMatchesADifferent(vec![
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
                ])],
            },
        ]),
    )
}
