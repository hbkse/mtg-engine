use crate::ids::MIRROR_ROOM_FRACTURED_REALM;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mirror Room // Fractured Realm
// Mirror Room: When you unlock this door, create a token that's a copy of target creature you control, except it's a Reflection in addition to its other creature types.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Fractured Realm: If a triggered ability of a permanent you control triggers, that ability triggers an additional time.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = MIRROR_ROOM_FRACTURED_REALM;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Mirror Room", "{2}{U}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::creature().you_control()],
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: false,
                        of: Objects::Target(0),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec!["Reflection".into()],
                        player: None,
                        except: Default::default(),
},
                )
                .with_text("When you unlock this door, create a token that's a copy of target creature you control, except it's a Reflection in addition to its other creature types."),
            ),
        CardDefinition::enchantment(id, "Fractured Realm", "{5}{U}{U}")
            .with_subtypes(&["Room"])
            // Rule 603.2d.
            .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
                sources: ObjectFilter::permanent().you_control(),
                cause: None,
            })),
    )
}
