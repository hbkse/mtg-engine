use crate::ids::HIGHLY_ILLOGICAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Highly Illogical: Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
// Counter target spell with mana value 2 or less. If this spell was kicked, instead counter target spell.
pub fn card() -> CardDefinition {
    // Rule 601.2c: unkicked, the target is a spell with mana value 2 or
    // less; kicked, any spell.
    CardDefinition::instant(HIGHLY_ILLOGICAL, "Highly Illogical", "{1}{U}")
        .with_ability(Ability::kicker("{1}{U}"))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::spell().max_mana_value(2)).unless_kicked(),
                TargetSpec::spell().if_kicked(),
            ],
            Effect::counter(0),
        )
}
