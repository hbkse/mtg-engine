use crate::ids::GALADHRIM_BOW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Galadhrim Bow: Flash
// When this Equipment enters, attach it to target creature you control. Untap that creature.
// Equipped creature gets +1/+2 and has reach.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GALADHRIM_BOW, "Galadhrim Bow", "{2}{G}", "{2}")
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
                    Effect::Untap(Objects::Target(0)),
                ]),
            )
            .with_text("When this Equipment enters, attach it to target creature you control. Untap that creature."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
}
