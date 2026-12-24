use crate::ids::STARFORGED_SWORD;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Starforged Sword: Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, when it enters, they create a tapped 1/1 blue Fish creature token.)
// When this Equipment enters, if the gift was promised, attach this Equipment to target creature you control.
// Equipped creature gets +3/+3 and loses flying.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(STARFORGED_SWORD, "Starforged Sword", "{4}", "{3}")
        .gift(Gift::TappedFish)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::GiftPromised,
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, if the gift was promised, attach this Equipment to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                lose_keywords: vec![Flying],
                ..Default::default()
            },
        }))
}
