use crate::helpers::*;
use crate::ids::URBORG_LHURGOYF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Urborg Lhurgoyf: Kicker {U} and/or {B} (You may pay an additional {U} and/or {B} as you cast this spell.)
// As this creature enters, mill three cards for each time it was kicked.
// Urborg Lhurgoyf's power is equal to the number of creature cards in your graveyard and its toughness is equal to that number plus 1.
pub fn card() -> CardDefinition {
    let creature_cards = || count(creature_card_in_your_graveyard());
    CardDefinition::creature(
        URBORG_LHURGOYF,
        "Urborg Lhurgoyf",
        "{1}{G}",
        &["Lhurgoyf"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::kicker("{U}"))
    .with_ability(Ability::kicker("{B}"))
    // Rules 614.1c / 702.33d: as it enters, for the kicker costs paid for
    // the spell it was (400.7d).
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Scaled(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::TimesKicked,
                }),
                3,
            ),
        }),
    }))
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: creature_cards(),
            toughness: Amount::Plus(Box::new(creature_cards()), 1),
        },
    ))
}
