use crate::ids::EASY_PREY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Easy Prey: Destroy target creature with mana value 2 or less.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(EASY_PREY, "Easy Prey", "{1}{B}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().max_mana_value(2),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
