use crate::helpers::*;
use crate::ids::PENTARCH_PALADIN;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pentarch Paladin: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// As this creature enters, choose a color.
// {W}{W}, {T}: Destroy target permanent of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PENTARCH_PALADIN,
        "Pentarch Paladin",
        "{2}{W}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(Ability::flanking())
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().chosen_color())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{W}{W}, {T}: Destroy target permanent of the chosen color."),
    )
}
