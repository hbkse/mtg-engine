use crate::ids::QUICK_DRAW_DAGGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quick-Draw Dagger: Flash
// When this Equipment enters, attach it to target creature you control. That creature gains first strike until end of turn.
// Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(QUICK_DRAW_DAGGER, "Quick-Draw Dagger", "{3}", "{1}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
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
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
