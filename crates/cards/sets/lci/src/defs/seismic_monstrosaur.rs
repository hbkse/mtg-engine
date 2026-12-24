use crate::helpers::*;
use crate::ids::SEISMIC_MONSTROSAUR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Seismic Monstrosaur: Trample
// {2}{R}, Sacrifice a land: Draw a card.
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEISMIC_MONSTROSAUR,
        "Seismic Monstrosaur",
        "{4}{R}{R}",
        &["Dinosaur"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{R}, Sacrifice a land: Draw a card."),
    )
    .with_ability(Ability::typecycling("Mountain", "{2}"))
}
