use crate::ids::ARMGUARD_FAMILIAR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Armguard Familiar: Ward {2} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Equipped creature gets +2/+1 and has ward {2}.
// Reconfigure {4} ({4}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMGUARD_FAMILIAR,
        "Armguard Familiar",
        "{1}{U}",
        &["Equipment", "Beast"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
    .with_reconfigure("{4}")
}
