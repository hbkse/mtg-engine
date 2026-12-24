use crate::ids::MAUL_OF_THE_SKYCLAVES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maul of the Skyclaves: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +2/+2 and has flying and first strike.
// Equip {2}{W}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        MAUL_OF_THE_SKYCLAVES,
        "Maul of the Skyclaves",
        "{2}{W}",
        "{2}{W}{W}",
    )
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
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
}
