use crate::helpers::*;
use crate::ids::ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Arguel's Blood Fast: {1}{B}, Pay 2 life: Draw a card.
// At the beginning of your upkeep, if you have 5 or less life, you may transform Arguel's Blood Fast.
// // Temple of Aclazotz: (Transforms from Arguel's Blood Fast.)
// {T}: Add {B}.
// {T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ,
        "Arguel's Blood Fast",
        "{1}{B}",
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::PayLife(2)],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{B}, Pay 2 life: Draw a card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            // Five or less life: not six or more.
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 6,
            })),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Transform(Objects::This)),
            },
        )
        .with_text("At the beginning of your upkeep, if you have 5 or less life, you may transform Arguel's Blood Fast."),
    )
    .with_back_face(
        CardDefinition::land(
            ARGUELS_BLOOD_FAST_TEMPLE_OF_ACLAZOTZ,
            "Temple of Aclazotz",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature()),
                ],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Toughness,
                    },
                },
            )
            .with_text("{T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness."),
        ),
    )
}
