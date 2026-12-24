use crate::ids::SPELL_BURST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spell Burst: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Counter target spell with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_BURST, "Spell Burst", "{X}{U}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            // Rule 107.3a: X is the value chosen as this was cast.
            vec![TargetSpec::object(
                ObjectFilter::spell().mana_value_amount(Amount::X),
            )],
            Effect::counter(0),
        )
}
