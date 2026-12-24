use crate::helpers::*;
use crate::ids::KITHKIN_DAGGERDARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kithkin Daggerdare: {G}, {T}: Target attacking creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITHKIN_DAGGERDARE,
        "Kithkin Daggerdare",
        "{1}{G}",
        &["Kithkin", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::pump(0, 2, 2),
        )
        .with_text("{G}, {T}: Target attacking creature gets +2/+2 until end of turn."),
    )
}
