use crate::ids::MONSTROUS_WAR_LEECH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Monstrous War-Leech: Kicker {U} (You may pay an additional {U} as you cast this spell.)
// As this creature enters, if it was kicked, mill four cards. (To mill a card, put the top card of your library into your graveyard.)
// Monstrous War-Leech's power and toughness are each equal to the greatest mana value among cards in your graveyard.
pub fn card() -> CardDefinition {
    let greatest = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
        what: Aggregate::GreatestManaValue,
    };
    CardDefinition::creature(
        MONSTROUS_WAR_LEECH,
        "Monstrous War-Leech",
        "{3}{B}",
        &["Leech", "Horror"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::kicker("{U}"))
    // Rule 614.1c: as it enters, before it's on the battlefield.
    // Rule 614.1c: as it enters, before it's on the battlefield; "if it
    // was kicked" is about the spell it was (702.33d, 614.12).
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::when(
            Condition::Kicked,
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            },
        )),
    }))
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: greatest(),
            toughness: greatest(),
        },
    ))
}
