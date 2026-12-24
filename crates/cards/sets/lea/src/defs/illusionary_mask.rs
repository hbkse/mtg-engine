use crate::helpers::*;
use crate::ids::ILLUSIONARY_MASK;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Illusionary Mask: {X}: You may choose a creature card in your hand whose mana cost could be paid by some amount of, or all of, the mana you spent on {X}. If you do, you may cast that card face down as a 2/2 creature spell without paying its mana cost. If the creature that spell becomes as it resolves has not been turned face up and would assign or deal damage, be dealt damage, or become tapped, instead it's turned face up and assigns or deals damage, is dealt damage, or becomes tapped. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ILLUSIONARY_MASK, "Illusionary Mask", "{2}").with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{X}")],
                vec![],
                Effect::may_cast(
                    Objects::Matching(
                        ObjectFilter::card_in_hand()
                            .you_own()
                            .with_type(CardType::Creature)
                            .with(Predicate::ManaCostPayableByManaSpentOnX),
                    ),
                    true,
                )
                .cast_face_down(),
            )
        })
        .with_text("{X}: You may choose a creature card in your hand whose mana cost could be paid by some amount of, or all of, the mana you spent on {X}. If you do, you may cast that card face down as a 2/2 creature spell without paying its mana cost. If the creature that spell becomes as it resolves has not been turned face up and would assign or deal damage, be dealt damage, or become tapped, instead it's turned face up and assigns or deals damage, is dealt damage, or becomes tapped. Activate only as a sorcery."),
    )
}
