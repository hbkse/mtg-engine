use crate::helpers::*;
use crate::ids::CANDLETRAP;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::Defender, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Candletrap: Enchant creature
// Enchanted creature has defender.
// Prevent all combat damage that would be dealt by enchanted creature.
// Coven — {2}{W}, Sacrifice this Aura: Exile enchanted creature. Activate only if you control three or more creatures with different powers.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CANDLETRAP, "Candletrap", "{W}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Defender))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::attached()),
            amount: Default::default(),
            then: None,
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(coven()),
                ..ActivatedAbility::new(
                    vec![mana("{2}{W}"), Cost::SacrificeThis],
                    vec![],
                    Effect::Exile {
                        what: Objects::Attached,
                        until_source_leaves: false,
                    },
                )
            })
            .with_text("Coven — {2}{W}, Sacrifice this Aura: Exile enchanted creature. Activate only if you control three or more creatures with different powers."),
        )
}
