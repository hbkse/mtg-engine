use crate::ids::REVERENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Reverence: Creatures with power 2 or less can't attack you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REVERENCE, "Reverence", "{2}{W}{W}").with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::creature().max_power(2),
            restriction: Restriction::cant_attack_player(Who::You),
        },
    ))
}
