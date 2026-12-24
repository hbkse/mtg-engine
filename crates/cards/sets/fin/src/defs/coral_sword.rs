use crate::ids::CORAL_SWORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coral Sword: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains first strike until end of turn.
// Equipped creature gets +1/+0.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CORAL_SWORD, "Coral Sword", "{R}", "{1}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. That creature gains first strike until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
}
