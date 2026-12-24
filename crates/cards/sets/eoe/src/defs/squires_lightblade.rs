use crate::ids::SQUIRES_LIGHTBLADE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Squire's Lightblade: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains first strike until end of turn.
// Equipped creature gets +1/+0.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SQUIRES_LIGHTBLADE, "Squire's Lightblade", "{W}", "{3}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::Target(0),
                    },
                    Effect::gain_keyword(Objects::Target(0), FirstStrike),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. That creature gains first strike until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
}
