use crate::ids::INVASION_OF_KARSUS_REFRACTION_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Invasion of Karsus: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, it deals 3 damage to each creature and each planeswalker.
// // Refraction Elemental: Ward—Pay 2 life.
// Whenever you cast a spell, this creature deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_KARSUS_REFRACTION_ELEMENTAL,
        "Invasion of Karsus",
        "{2}{R}{R}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Planeswalker]),
            ),
            amount: Amount::Fixed(3),
        })
        .with_text(
            "When this Siege enters, it deals 3 damage to each creature and each planeswalker.",
        ),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_KARSUS_REFRACTION_ELEMENTAL,
            "Refraction Elemental",
            "",
            &["Elemental"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::ward_with(
            ResolutionCost::Life {
                amount: Amount::Fixed(2),
            },
            "Pay 2 life.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Whenever you cast a spell, this creature deals 2 damage to each opponent."),
        ),
    )
}
