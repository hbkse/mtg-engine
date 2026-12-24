use crate::helpers::*;
use crate::ids::OBSCURING_AETHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Obscuring Aether: Face-down creature spells you cast cost {1} less to cast.
// {1}{G}: Turn this enchantment face down. (It becomes a 2/2 creature.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OBSCURING_AETHER, "Obscuring Aether", "{G}")
        // Rule 118.7a.
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .face_down(true),
            amount: 1,
            per: None,
        }))
        // Rules 708.2a-b.
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![],
                Effect::TurnFaceDown(Objects::This),
            )
            .with_text("{1}{G}: Turn this enchantment face down."),
        )
}
