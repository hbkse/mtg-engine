use crate::helpers::*;
use crate::ids::REITERATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Reiterate: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REITERATE, "Reiterate", "{1}{R}{R}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            // Rule 707.10c: the copy's controller may choose new targets.
            Effect::copy_spell(0),
        )
}
