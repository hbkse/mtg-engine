use crate::ids::BATLETH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bat'leth: When this Equipment enters, target creature an opponent controls gets -2/-2 until end of turn.
// Equipped creature gets +2/+0.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BATLETH, "Bat'leth", "{2}{B}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                Effect::pump(0, -2, -2),
            )
            .with_text("When this Equipment enters, target creature an opponent controls gets -2/-2 until end of turn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
