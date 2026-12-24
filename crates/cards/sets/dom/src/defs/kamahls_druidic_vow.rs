use crate::ids::KAMAHLS_DRUIDIC_VOW;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kamahl's Druidic Vow: (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
// Look at the top X cards of your library. You may put any number of land and/or legendary permanent cards with mana value X or less from among them onto the battlefield. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KAMAHLS_DRUIDIC_VOW, "Kamahl's Druidic Vow", "{X}{G}{G}")
        .legendary()
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::X),
                filter: ObjectFilter::card_in_library()
                    .any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                        ObjectFilter::in_zone(FilterZone::Any)
                            .supertype(Supertype::Legendary)
                            .any_type(&[
                                CardType::Artifact,
                                CardType::Creature,
                                CardType::Enchantment,
                                CardType::Planeswalker,
                                CardType::Land,
                                CardType::Battle,
                            ]),
                    ])
                    .max_mana_value_amount(Amount::X),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
}
