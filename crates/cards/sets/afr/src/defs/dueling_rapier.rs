use crate::ids::DUELING_RAPIER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dueling Rapier: Flash
// When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +2/+0.
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DUELING_RAPIER, "Dueling Rapier", "{R}", "{4}")
        .with_keywords(&[Keyword::Flash])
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
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
