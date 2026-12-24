use crate::ids::HAMMERHAND;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hammerhand: Enchant creature
// When this Aura enters, target creature can't block this turn.
// Enchanted creature gets +1/+1 and has haste.
pub fn card() -> CardDefinition {
    CardDefinition::aura(HAMMERHAND, "Hammerhand", "{R}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("When this Aura enters, target creature can't block this turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
