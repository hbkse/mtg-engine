use crate::helpers::*;
use crate::ids::NECROMANCY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necromancy: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step.
// When this enchantment enters, if it's on the battlefield, it becomes an Aura with "enchant creature put onto the battlefield with Necromancy." Put target creature card from a graveyard onto the battlefield under your control and attach this enchantment to it. When this enchantment leaves the battlefield, that creature's controller sacrifices it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NECROMANCY, "Necromancy", "{2}{B}")
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::attached_self(),
        }))
        .with_ability(Ability::Static(
            StaticAbility::DelayedIfCastWithoutSorceryTiming {
                at: DelayedAt::NextCleanup,
                effect: Box::new(Effect::its_controller_sacrifices(Objects::Triggering)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )],
                reanimate_enchanting(
                    Objects::Target(0),
                    false,
                    CharacteristicChanges {
                        add_subtypes: vec!["Aura".into()],
                        ..Default::default()
                    },
                ),
            )
            .with_text("When this enchantment enters, if it's on the battlefield, it becomes an Aura with \"enchant creature put onto the battlefield with Necromancy.\" Put target creature card from a graveyard onto the battlefield under your control and attach this enchantment to it. When this enchantment leaves the battlefield, that creature's controller sacrifices it."),
        )
}
