use crate::helpers::*;
use crate::ids::MUTUAL_DESTRUCTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mutual Destruction: This spell has flash as long as you control a permanent with flash.
// As an additional cost to cast this spell, sacrifice a creature.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MUTUAL_DESTRUCTION, "Mutual Destruction", "{B}")
        .with_ability(Ability::has_flash_as_long_as(you_control_one(
            ObjectFilter::permanent()
                .with_keyword(Keyword::Flash)
                .you_control(),
        )))
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
