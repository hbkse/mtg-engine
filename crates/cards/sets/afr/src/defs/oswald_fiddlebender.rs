use crate::helpers::*;
use crate::ids::OSWALD_FIDDLEBENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Oswald Fiddlebender: Magical Tinkering — {W}, {T}, Sacrifice an artifact: Search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put it onto the battlefield, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OSWALD_FIDDLEBENDER, "Oswald Fiddlebender", "{1}{W}", &["Gnome", "Artificer"], 2, 2)
    .legendary()
    .with_ability(Ability::activated_sorcery(
        vec![
            mana("{W}"),
            Cost::Tap,
            Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control()),
        ],
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Artifact)
                .mana_value_amount(Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::ManaValue,
                    }),
                    1,
                )),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::Battlefield,
        },
    )
    .with_text("Magical Tinkering — {W}, {T}, Sacrifice an artifact: Search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put it onto the battlefield, then shuffle. Activate only as a sorcery."))
}
