use crate::helpers::*;
use crate::ids::ARACHNE_PSIONIC_WEAVER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Arachne, Psionic Weaver: Web-slinging {W} (You may cast this spell for {W} if you also return a tapped creature you control to its owner's hand.)
// As Arachne enters, look at an opponent's hand, then choose a card type other than creature.
// Spells of the chosen type cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARACHNE_PSIONIC_WEAVER,
        "Arachne, Psionic Weaver",
        "{2}{W}",
        &["Spider", "Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{W}"))
    .with_ability(Ability::Static(StaticAbility::AsEntersChoose {
        kind: EnterChoiceKind::CardType,
        look_at_opponents_hand: true,
        among: strings(&[
            "Artifact",
            "Battle",
            "Enchantment",
            "Instant",
            "Kindred",
            "Land",
            "Planeswalker",
            "Sorcery",
        ]),
        among_opponents_hands: false,
        by_opponent: false,
        abilities: vec![],
    }))
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell().chosen_card_type(),
        amount: 1,
    }))
}
