use crate::helpers::*;
use crate::ids::ANIMATE_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Objects};
use mtg_engine_core::target::ObjectFilter;

fn enchantable() -> ObjectFilter {
    ObjectFilter::card_in_graveyard().with_type(CardType::Creature)
}

// Animate Dead: Enchant creature card in a graveyard
// When this Aura enters, if it's on the battlefield, it loses "enchant creature card in a graveyard" and gains "enchant creature put onto the battlefield with this Aura." Return enchanted creature card to the battlefield under your control and attach this Aura to it. When this Aura leaves the battlefield, that creature's controller sacrifices it.
// Enchanted creature gets -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ANIMATE_DEAD, "Animate Dead", "{1}{B}", enchantable())
        .with_ability(
            Ability::when_enters(reanimate_enchanting(
                Objects::Attached,
                false,
                CharacteristicChanges {
                    lose_abilities: vec![Ability::Enchant(enchantable())],
                    ..Default::default()
                },
            ))
            .with_text("When this Aura enters, if it's on the battlefield, it loses \"enchant creature card in a graveyard\" and gains \"enchant creature put onto the battlefield with this Aura.\" Return enchanted creature card to the battlefield under your control and attach this Aura to it. When this Aura leaves the battlefield, that creature's controller sacrifices it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), -1, 0))
}
