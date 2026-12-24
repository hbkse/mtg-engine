use crate::ids::HOOKBLADE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hookblade: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +1/+0.
// During your turn, equipped creature has flying.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HOOKBLADE, "Hookblade", "{1}{W}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
}
