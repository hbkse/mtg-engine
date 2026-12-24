use crate::ids::COLLECTED_CONJURING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Collected Conjuring: Exile the top six cards of your library. You may cast up to two sorcery spells with mana value 3 or less from among them without paying their mana costs. Put the exiled cards not cast this way on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COLLECTED_CONJURING, "Collected Conjuring", "{2}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(6)),
            })
            .named("exiled"),
            // Rules 608.2g / 601.2b-c: cast one at a time while this resolves;
            // type and mana value are the spell's as cast.
            Effect::cast_any_number(Objects::named("exiled"), true)
                .cast_up_to(2)
                .casting_spells(
                    ObjectFilter::spell()
                        .with_type(CardType::Sorcery)
                        .max_mana_value(3),
                ),
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                ),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
