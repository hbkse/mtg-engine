use crate::helpers::*;
use crate::ids::ERADICATOR_VALKYRIE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Eradicator Valkyrie: Flying, lifelink, hexproof from planeswalkers
// Boast — {1}{B}, Sacrifice a creature: Each opponent sacrifices a creature or planeswalker. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERADICATOR_VALKYRIE,
        "Eradicator Valkyrie",
        "{2}{B}{B}",
        &["Angel", "Berserker"],
        4,
        3,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Planeswalker),
    ))
    .with_ability(
        Ability::boast(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: creature_or_planeswalker(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Boast — {1}{B}, Sacrifice a creature: Each opponent sacrifices a creature or planeswalker."),
    )
}
