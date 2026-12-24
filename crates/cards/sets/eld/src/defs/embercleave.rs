use crate::ids::EMBERCLEAVE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Embercleave: Flash
// This spell costs {1} less to cast for each attacking creature you control.
// When Embercleave enters, attach it to target creature you control.
// Equipped creature gets +1/+1 and has double strike and trample.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(EMBERCLEAVE, "Embercleave", "{4}{R}{R}", "{3}")
        .legendary()
        .with_keywords(&[Flash])
        .with_ability(Ability::Affinity(
            ObjectFilter::creature().attacking().you_control(),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When Embercleave enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), DoubleStrike))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
