use crate::ids::FOUL_PRESENCE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Foul Presence: Enchant creature
// Enchanted creature gets -1/-1 and has "{T}: Target creature gets -1/-1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FOUL_PRESENCE,
        "Foul Presence",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(-1),
        toughness: Amount::Fixed(-1),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, -1, -1),
            )
            .with_text("{T}: Target creature gets -1/-1 until end of turn."),
        ),
    }))
}
